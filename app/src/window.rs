//! The window: winit for events, wgpu to show the frame. The game's
//! picture (400 x 254, palette already applied on the CPU) is uploaded as
//! a texture each frame and drawn as one triangle, scaled to the largest
//! 4:3 rectangle that fits (F7: hard pixels or smoothed).
//!
//! The game runs on its own thread ([`run_game`]), paced to the board's
//! frame rate, with the sound. It hands over each frame's picture and
//! reads the keys at every frame, also the frames that go by inside one
//! rewrite (the test menu polls its switches with interrupts off), so
//! the window keeps drawing whatever the game does.
//!
//! Drawing has a thread too ([`Renderer`]): it waits for the display, and
//! key and gamepad events, on the main thread, do not wait with it.

use crate::gpu::Gpu;
use crate::input;
use crate::Opts;
use std::cell::RefCell;
use std::collections::HashSet;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use umk3_port::native::machine::{Board, FRAME_SECONDS, HEIGHT};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// What the window and the game thread share.
struct Shared {
    /// Input ports 0, 1 and 3.
    ports: Mutex<input::Latch>,
    /// The window's new size, for the renderer.
    size: Mutex<Option<(u32, u32)>>,
    fast: AtomicBool,
    quit: AtomicBool,
    /// The latest picture and its frame number.
    picture: Mutex<(u64, Vec<u8>)>,
    /// Why the game stopped, once it has.
    stopped: Mutex<Option<String>>,
    /// Draw from the display list (F9 toggles).
    use_list: AtomicBool,
    /// Vector mode (F8 toggles).
    vector: AtomicBool,
    /// The picture filter (F7 steps through).
    filter: AtomicU8,
    controls: Mutex<input::Controls>,
    /// Practice's strip as it is from now on, until the window takes it.
    hud: Mutex<Option<Option<Vec<u8>>>>,
    /// The menu's wait for a key or button to give to a control.
    bind: Mutex<Bind>,
    /// Atlas changes not yet taken by the window, in order, and the latest
    /// game frame's list (frame number; None: not drawable). One lock, so
    /// the window never takes a list without the sprites it uses.
    list: Mutex<(Vec<crate::listgpu::Upload>, Option<(u64, Option<crate::listgpu::FrameData>)>)>,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Bind {
    #[default]
    None,
    /// The menu waits: the next one is for this slot.
    Wait(usize),
    /// It came (or will not).
    Done,
}

/// Where the controls are kept: UMK3_CONTROLS, else in the user's
/// settings directory.
fn controls_file() -> Option<std::path::PathBuf> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    if let Some(p) = var("UMK3_CONTROLS") {
        return Some(p);
    }
    let dir = var("XDG_CONFIG_HOME").or_else(|| var("APPDATA")).or_else(|| var("HOME").map(|h| h.join(".config")))?;
    Some(dir.join("umk3-rust").join("controls.txt"))
}

fn save_controls(c: &input::Controls) {
    let Some(p) = controls_file() else { return };
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Err(e) = std::fs::write(&p, c.text()) {
        eprintln!("{}: {e}", p.display());
    }
}

/// F3: the page that takes bug reports and feature requests, in the browser.
fn open_report() {
    let url = format!("https://texturepacks.art/umk3/?report=native-{}", std::env::consts::OS);
    let r = if cfg!(target_os = "windows") {
        std::process::Command::new("explorer").arg(&url).spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(&url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(&url).spawn()
    };
    match r {
        // (Waited for, so that it does not stay a zombie.)
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(e) => eprintln!("report a problem at {url} ({e})"),
    }
}

/// The game thread's per-frame work, done for frames that end between
/// rewrites and for those that go by inside one.
struct Pacer {
    shared: Arc<Shared>,
    opts: Arc<Opts>,
    audio: Option<crate::audio::Audio>,
    next: Instant,
    rgba: Vec<u8>,
    prep: crate::listgpu::Prep,
    hud: crate::hud::Hud,
}

impl Pacer {
    /// The menu's controls pages.
    fn binding(&mut self, b: &mut Board) {
        let menu = &mut b.menu;
        if std::mem::take(&mut menu.want_defaults) {
            let mut c = self.shared.controls.lock().unwrap();
            *c = Default::default();
            save_controls(&c);
            menu.binds.clear();
        }
        let mut bind = self.shared.bind.lock().unwrap();
        match (menu.capture, *bind) {
            (Some(s), Bind::None) => *bind = Bind::Wait(s),
            (Some(_), Bind::Done) => {
                *bind = Bind::None;
                menu.binds.clear();
                menu.captured();
            }
            (None, b) if b != Bind::None => *bind = Bind::None,
            _ => {}
        }
        drop(bind);
        if menu.binds.is_empty() {
            menu.set_binds(self.shared.controls.lock().unwrap().names());
        }
    }

    /// A frame went by: picture, sound, CMOS, wait for the frame's time,
    /// then the inputs for the next. False once the window has closed.
    fn frame_done(&mut self, b: &mut Board) -> bool {
        // The menu's options, and the keys that do the same.
        if let Some(v) = b.menu.want_filter.take() {
            self.shared.filter.store(v, Ordering::Relaxed);
        }
        if let Some(v) = b.menu.want_vector.take() {
            self.shared.vector.store(v, Ordering::Relaxed);
        }
        b.menu.filter = self.shared.filter.load(Ordering::Relaxed);
        b.menu.vector = self.shared.vector.load(Ordering::Relaxed);
        self.binding(b);
        let s = std::mem::take(&mut b.sound.samples);
        if let Some(a) = self.audio.as_mut() {
            a.push(&s, umk3_port::native::dcs::SAMPLE_RATE as f64);
        }
        if b.frames % 274 == 0 {
            crate::save_cmos_board(b, &self.opts);
        }
        let fast = self.shared.fast.load(Ordering::Relaxed);
        // Fast-forward: show every 8th frame, do not wait.
        if !fast || b.frames % 8 == 0 {
            let use_list = self.shared.use_list.load(Ordering::Relaxed);
            // (The board's own picture is drawn only for screens without a list.)
            b.set_lazy(use_list);
            let mut ups = Vec::new();
            let mut f = None;
            if use_list {
                self.prep.set_vector(self.shared.vector.load(Ordering::Relaxed), &mut ups);
                f = self.prep.prepare(b, &mut ups);
            }
            // The picture before the list that says to show it.
            if f.is_none() {
                b.scanout(&mut self.rgba);
                let mut p = self.shared.picture.lock().unwrap();
                p.0 = b.frames;
                p.1.copy_from_slice(&self.rgba);
            }
            if let Some(strip) = self.hud.update(&b.menu, &b.rom, &b.gfx, self.opts.picture_width()) {
                *self.shared.hud.lock().unwrap() = Some(strip.map(<[u8]>::to_vec));
            }
            let mut l = self.shared.list.lock().unwrap();
            l.0.extend(ups);
            l.1 = Some((b.frames, f));
        }
        if !fast {
            let now = Instant::now();
            if self.next > now {
                std::thread::sleep(self.next - now);
            }
            self.next += Duration::from_secs_f64(FRAME_SECONDS);
            if self.next + Duration::from_millis(100) < Instant::now() {
                self.next = Instant::now();
            }
        } else {
            self.next = Instant::now();
        }
        [b.ports[0], b.ports[1], b.ports[3]] = self.shared.ports.lock().unwrap().take();
        !self.shared.quit.load(Ordering::Relaxed)
    }
}

/// The game thread: loads the machine (it is not Send, so it is made
/// here), says on `ready` whether that worked, then runs frames until
/// the window closes or the game stops.
fn run_game(opts: Arc<Opts>, shared: Arc<Shared>, ready: mpsc::Sender<Result<(), String>>) {
    let mut machine = match crate::load(&opts) {
        Ok(m) => m,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let audio = if machine.board.sound.dcs.is_some() {
        crate::audio::Audio::open().map_err(|e| eprintln!("sound: {e}")).ok()
    } else {
        None
    };
    machine.board.lists = true;
    machine.board.early = true;
    machine.board.set_lazy(!opts.exact);
    let prep = match crate::prep_for(&opts) {
        Ok(p) => p,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let _ = ready.send(Ok(()));
    let pacer = Rc::new(RefCell::new(Pacer { shared: shared.clone(), opts: opts.clone(), audio, next: Instant::now(), rgba: vec![0; opts.picture_width() * HEIGHT * 4], prep, hud: Default::default() }));
    let inner = pacer.clone();
    machine.board.on_inner_frame = Some(Box::new(move |b| inner.borrow_mut().frame_done(b)));
    loop {
        if let Err(s) = machine.run_frame() {
            if !matches!(&s, umk3_port::native::machine::Stop::Panic { msg, .. } if msg == "stopped") {
                crate::report(&s, machine.board.frames);
                *shared.stopped.lock().unwrap() = Some(format!("{s:?}"));
            }
            break;
        }
        if !pacer.borrow_mut().frame_done(&mut machine.board) {
            break;
        }
    }
    crate::save_cmos_board(&machine.board, &opts);
}

struct App {
    window: Option<Arc<Window>>,
    shared: Arc<Shared>,
    pw: usize,
    render: Option<std::thread::JoinHandle<()>>,
    keys: HashSet<KeyCode>,
    pads: input::Pads,
    /// The pads' buttons as last looked at.
    pads_were: [u32; 2],
    stopped_shown: bool,
    error: Option<String>,
}

impl App {
    /// The key or button the menu waits for.
    fn bind(&self, set: impl FnOnce(&mut input::Controls, usize) -> bool) {
        let mut b = self.shared.bind.lock().unwrap();
        let Bind::Wait(slot) = *b else { return };
        let mut c = self.shared.controls.lock().unwrap();
        if set(&mut c, slot) {
            save_controls(&c);
            *b = Bind::Done;
        }
    }

    fn keys_changed(&self) {
        let held: Vec<String> = self.keys.iter().map(|k| format!("{k:?}")).collect();
        let bits = if matches!(*self.shared.bind.lock().unwrap(), Bind::Wait(_)) {
            [0; 2]
        } else {
            let c = self.shared.controls.lock().unwrap();
            [0, 1].map(|n| {
                let (stick, buttons) = self.pads.raw(n);
                stick | c.pad_bits(n, buttons) | c.key_bits(n, |k| held.iter().any(|h| h == k))
            })
        };
        let p = input::ports(bits[0], bits[1], self.keys.contains(&KeyCode::F2), self.keys.contains(&KeyCode::F4));
        self.shared.ports.lock().unwrap().set(p);
        self.shared.fast.store(self.keys.contains(&KeyCode::Tab), Ordering::Relaxed);
    }
}

/// The drawing thread: once per display refresh, the game's latest.
struct Renderer {
    shared: Arc<Shared>,
    gpu: Gpu,
    rgba: Vec<u8>,
    /// Frame number of the picture last uploaded.
    shown: u64,
    /// Frame number of the list last taken, and when it came.
    list_n: u64,
    list_at: Instant,
}

impl Renderer {
    fn run(mut self) {
        while !self.shared.quit.load(Ordering::Relaxed) {
            if let Some((w, h)) = self.shared.size.lock().unwrap().take() {
                self.gpu.resize(w, h);
                self.shown = u64::MAX;
            }
            // The wait for the display first, then what there is to show.
            match self.gpu.acquire() {
                Some(f) => self.present(f),
                None => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }

    /// Takes the game's latest picture and list, and draws.
    fn present(&mut self, frame: wgpu::SurfaceTexture) {
        let g = &mut self.gpu;
        {
            let p = self.shared.picture.lock().unwrap();
            if p.0 != self.shown {
                self.shown = p.0;
                self.rgba.copy_from_slice(&p.1);
                drop(p);
                g.upload(&self.rgba);
            }
        }
        if let Some(strip) = self.shared.hud.lock().unwrap().take() {
            g.overlay(strip.as_deref());
        }
        let t = (self.list_at.elapsed().as_secs_f64() / FRAME_SECONDS).min(1.0) as f32;
        g.filter = crate::gpu::Filter::from_index(self.shared.filter.load(Ordering::Relaxed));
        // (No list: the picture.)
        g.draw_to(frame, true, t);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.render.is_some() {
            return;
        }
        let attrs = Window::default_attributes().with_title("UMK3 (native)").with_inner_size(LogicalSize::new(800.0, 600.0));
        let window = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.error = Some(format!("window: {e}"));
                el.exit();
                return;
            }
        };
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone())));
        let size = window.inner_size();
        let w2 = window.clone();
        self.window = Some(window.clone());
        match pollster::block_on(Gpu::new(instance, window.into(), (size.width, size.height), self.pw as u32, Some(Box::new(move || w2.pre_present_notify())))) {
            Ok(gpu) => {
                let r = Renderer { shared: self.shared.clone(), gpu, rgba: vec![0; self.pw * HEIGHT * 4], shown: 0, list_n: 0, list_at: Instant::now() };
                match std::thread::Builder::new().name("draw".into()).spawn(move || r.run()) {
                    Ok(t) => self.render = Some(t),
                    Err(e) => {
                        self.error = Some(format!("draw thread: {e}"));
                        el.exit();
                        return;
                    }
                }
            }
            Err(e) => {
                self.error = Some(format!("wgpu: {e}"));
                el.exit();
                return;
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now()));
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                *self.shared.size.lock().unwrap() = Some((s.width, s.height));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            let binding = *self.shared.bind.lock().unwrap();
                            if let (Bind::Wait(slot), false) = (binding, event.repeat) {
                                if k == KeyCode::Escape {
                                    *self.shared.bind.lock().unwrap() = Bind::Done;
                                } else if !input::Controls::is_pad(slot) {
                                    self.bind(|c, s| c.set_key(s, &format!("{k:?}")));
                                }
                            } else if k == KeyCode::Escape {
                                el.exit();
                            }
                            if k == KeyCode::F3 && !event.repeat {
                                open_report();
                            }
                            if k == KeyCode::F7 && !event.repeat {
                                let v = (self.shared.filter.load(Ordering::Relaxed) + 1) % 3;
                                self.shared.filter.store(v, Ordering::Relaxed);
                            }
                            if k == KeyCode::F8 && !event.repeat {
                                let v = !self.shared.vector.load(Ordering::Relaxed);
                                self.shared.vector.store(v, Ordering::Relaxed);
                            }
                            if k == KeyCode::F9 && !event.repeat {
                                let v = !self.shared.use_list.load(Ordering::Relaxed);
                                self.shared.use_list.store(v, Ordering::Relaxed);
                            }
                            self.keys.insert(k);
                        }
                        ElementState::Released => {
                            self.keys.remove(&k);
                        }
                    }
                    self.keys_changed();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.pads.poll() {
            let now = [self.pads.raw(0).1, self.pads.raw(1).1];
            let new = (now[0] & !self.pads_were[0]) | (now[1] & !self.pads_were[1]);
            self.pads_were = now;
            if new != 0 {
                self.bind(|c, s| c.set_button(s, new.trailing_zeros()));
            }
            self.keys_changed();
        }
        if self.render.as_ref().is_some_and(|t| t.is_finished()) {
            self.error = Some("drawing stopped".into());
            el.exit();
        }
        if !self.stopped_shown && self.shared.stopped.lock().unwrap().is_some() {
            self.stopped_shown = true;
            if let Some(w) = &self.window {
                w.set_title("UMK3 (native) - stopped, see the terminal");
            }
        }
        // (Keys come as events; gamepads are looked at this often, with
        // none only for one being plugged in.)
        let wait = if self.pads.any() { 2 } else { 100 };
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(wait)));
    }

    /// The renderer ends while its window and display are still there.
    fn exiting(&mut self, _el: &ActiveEventLoop) {
        self.shared.quit.store(true, Ordering::Relaxed);
        if let Some(t) = self.render.take() {
            let _ = t.join();
        }
    }
}

pub fn play(opts: Opts) -> ExitCode {
    let pw = opts.picture_width();
    let shared = Arc::new(Shared {
        ports: Default::default(),
        size: Mutex::new(None),
        fast: AtomicBool::new(false),
        quit: AtomicBool::new(false),
        picture: Mutex::new((0, vec![0; pw * HEIGHT * 4])),
        stopped: Mutex::new(None),
        use_list: AtomicBool::new(!opts.exact),
        vector: AtomicBool::new(opts.vector),
        filter: AtomicU8::new(opts.filter),
        controls: Mutex::new(controls_file().and_then(|p| std::fs::read_to_string(p).ok()).map_or_else(Default::default, |t| input::Controls::from_text(&t))),
        bind: Default::default(),
        hud: Mutex::new(None),
        list: Mutex::new((Vec::new(), None)),
    });
    let (tx, rx) = mpsc::channel();
    let game = {
        let (opts, shared) = (Arc::new(opts), shared.clone());
        std::thread::Builder::new().name("game".into()).stack_size(64 << 20).spawn(move || {
            // A panic that gets out of the game (not a rewrite's: those are
            // Stops) still says why, in the terminal and the title.
            let s2 = shared.clone();
            if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_game(opts, shared, tx))) {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                eprintln!("game thread panicked: {msg}");
                *s2.stopped.lock().unwrap_or_else(|p| p.into_inner()) = Some(msg);
            }
        })
    };
    let game = match game {
        Ok(g) => g,
        Err(e) => {
            eprintln!("game thread: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Ok(Err(e)) | Err(e) = rx.recv().map_err(|e| e.to_string()) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    let el = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("event loop: {e}");
            shared.quit.store(true, Ordering::Relaxed);
            let _ = game.join();
            return ExitCode::FAILURE;
        }
    };
    let mut app = App {
        window: None,
        shared: shared.clone(),
        render: None,
        keys: HashSet::new(),
        pads: input::Pads::new(),
        pads_were: [0; 2],
        pw,
        stopped_shown: false,
        error: None,
    };
    let r = el.run_app(&mut app);
    shared.quit.store(true, Ordering::Relaxed);
    let _ = game.join();
    if let Err(e) = r {
        eprintln!("event loop: {e}");
        return ExitCode::FAILURE;
    }
    if let Some(e) = app.error {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
