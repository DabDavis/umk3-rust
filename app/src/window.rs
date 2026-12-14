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
use crate::online::{Frame, Input, Online, Whose};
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
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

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
    /// Wide screen shown (the options'; else the 4:3 middle of it).
    wide: AtomicBool,
    /// The CPU's difficulty, plus 1 (the options'; difficulty.txt).
    difficulty: AtomicU8,
    /// Practice's side not practising, plus 1, while the fighters are on
    /// screen (0: not practising): a pad's right stick moves it.
    dummy: AtomicU8,
    controls: Mutex<input::Controls>,
    /// Practice's strip as it is from now on, until the window takes it.
    hud: Mutex<Option<Option<Vec<u8>>>>,
    /// The menu's wait for a key or button to give to a control.
    bind: Mutex<Bind>,
    /// Online play: whose the controls are (a [`Whose`]), what came for
    /// the lobby, and the pads as they are.
    whose: AtomicU8,
    inputs: Mutex<Vec<Input>>,
    pads: Mutex<[(u16, u32); 2]>,
    /// Atlas changes not yet taken by the window, in order, and the latest
    /// game frame's list (frame number; None: not drawable). One lock, so
    /// the window never takes a list without the sprites it uses.
    list: Mutex<(Vec<crate::listgpu::Upload>, Option<(u64, Option<crate::listgpu::FrameData>)>)>,
    /// The drawing thread is to end (the window's surface is going: Android's app to the back).
    draw_stop: AtomicBool,
    /// A new drawing thread has an empty atlas: the sprites are sent again.
    atlas_lost: AtomicBool,
    /// What is laid over the whole window from now on (the touch screen's
    /// controls; Some(None): nothing), until the drawing thread takes it.
    screen: Mutex<Option<Option<(u32, u32, Vec<u8>)>>>,
    /// The lobby takes text (Android's keyboard comes up for it).
    want_text: AtomicBool,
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

/// Where the controls are kept: UMK3_CONTROLS, else with the settings.
fn controls_file() -> Option<std::path::PathBuf> {
    match std::env::var_os("UMK3_CONTROLS").filter(|v| !v.is_empty()) {
        Some(p) => Some(p.into()),
        None => crate::config("controls.txt"),
    }
}

fn save_controls(c: &input::Controls) {
    let Some(p) = controls_file() else { return };
    if let Err(e) = std::fs::write(&p, c.text()) {
        eprintln!("{}: {e}", p.display());
    }
}

/// Whether wide screen was last left on (the options': wide.txt).
fn wide_saved() -> bool {
    crate::config("wide.txt").and_then(|p| std::fs::read_to_string(p).ok()).map_or(true, |t| t.trim() != "0")
}

fn save_wide(on: bool) {
    let Some(p) = crate::config("wide.txt") else { return };
    if let Err(e) = std::fs::write(&p, if on { "1\n" } else { "0\n" }) {
        eprintln!("{}: {e}", p.display());
    }
}

/// The CPU's difficulty last chosen (the options': difficulty.txt), -1 to 1.
fn difficulty_saved() -> i8 {
    let t = crate::config("difficulty.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    match t.trim() {
        "easy" => -1,
        "hard" => 1,
        _ => 0,
    }
}

fn save_difficulty(v: i8) {
    let Some(p) = crate::config("difficulty.txt") else { return };
    let t = ["easy\n", "normal\n", "hard\n"][(v.clamp(-1, 1) + 1) as usize];
    if let Err(e) = std::fs::write(&p, t) {
        eprintln!("{}: {e}", p.display());
    }
}

/// F3: the page that takes bug reports and feature requests.
fn open_report() {
    browse(&format!("https://texturepacks.art/umk3/?report=native-{}", std::env::consts::OS));
}

/// A page, in the browser.
pub fn browse(url: &str) {
    #[cfg(target_os = "android")]
    return crate::android::open_link(url);
    #[allow(unreachable_code)]
    let r = if cfg!(target_os = "windows") {
        std::process::Command::new("explorer").arg(url).spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    match r {
        // (Waited for, so that it does not stay a zombie.)
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(e) => eprintln!("see {url} ({e})"),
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
    /// The pictures shown.
    shown: u64,
    /// Frames gone by inside one rewrite.
    inner: u32,
}

/// What there is to show after a frame.
enum Show<'a> {
    Game,
    Page(&'a [u8]),
    Nothing,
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
    /// `online`: the frame is a match's (or none went by in one).
    fn frame_done(&mut self, b: &mut Board, show: Show, online: bool, note: Option<&str>) -> bool {
        // The menu's options, and the keys that do the same.
        if let Some(v) = b.menu.want_filter.take() {
            self.shared.filter.store(v, Ordering::Relaxed);
        }
        if let Some(v) = b.menu.want_vector.take() {
            self.shared.vector.store(v, Ordering::Relaxed);
        }
        if let Some(v) = b.menu.want_wide.take() {
            self.shared.wide.store(v, Ordering::Relaxed);
            save_wide(v);
        }
        if let Some(v) = b.menu.want_difficulty.take() {
            self.shared.difficulty.store((v + 1) as u8, Ordering::Relaxed);
            save_difficulty(v);
        }
        b.menu.difficulty = self.shared.difficulty.load(Ordering::Relaxed) as i8 - 1;
        b.menu.filter = self.shared.filter.load(Ordering::Relaxed);
        b.menu.vector = self.shared.vector.load(Ordering::Relaxed);
        b.menu.wide = (self.opts.wide > 0).then(|| self.shared.wide.load(Ordering::Relaxed));
        let dummy = if b.menu.practice && b.menu.fighting && !online { b.menu.side() as u8 ^ 1 } else { 0xff };
        self.shared.dummy.store(dummy.wrapping_add(1), Ordering::Relaxed);
        if !online {
            self.binding(b);
        }
        let s = std::mem::take(&mut b.sound.samples);
        if let Some(a) = self.audio.as_mut() {
            a.push(&s, umk3_port::native::dcs::SAMPLE_RATE as f64);
        }
        // (A match's CMOS is not the player's.)
        if b.frames == CREDITS_AT && !online {
            crate::credits_top_up(&mut b.cmos, START_CREDITS);
        }
        if b.frames % 274 == 0 && !online {
            crate::save_cmos_board(b, &self.opts);
        }
        let fast = self.shared.fast.load(Ordering::Relaxed) && !online;
        // Fast-forward: show every 8th frame, do not wait.
        let shown = !fast || b.frames % 8 == 0;
        let told = if note.is_none() { crate::update::line() } else { None };
        let note = note.or(told.as_deref());
        if let Some(strip) = self.hud.update(&b.menu, note, &b.rom, &b.gfx, self.opts.picture_width()) {
            *self.shared.hud.lock().unwrap() = Some(strip.map(<[u8]>::to_vec));
        }
        if let (Show::Page(px), true) = (&show, shown) {
            self.shown += 1;
            let mut p = self.shared.picture.lock().unwrap();
            p.0 = self.shown;
            p.1.copy_from_slice(px);
            drop(p);
            self.shared.list.lock().unwrap().1 = Some((self.shown, None));
        }
        if let (Show::Game, true) = (show, shown) {
            self.shown += 1;
            let use_list = self.shared.use_list.load(Ordering::Relaxed);
            // (The board's own picture is drawn only for screens without a list.)
            b.set_lazy(use_list);
            let mut ups = Vec::new();
            let mut f = None;
            if use_list {
                if self.shared.atlas_lost.swap(false, Ordering::Relaxed) {
                    self.prep.start_over(&mut ups);
                    self.hud = Default::default();
                }
                self.prep.set_vector(self.shared.vector.load(Ordering::Relaxed), &mut ups);
                f = self.prep.prepare(b, &mut ups);
            }
            // The picture before the list that says to show it.
            if f.is_none() {
                b.scanout(&mut self.rgba);
                let mut p = self.shared.picture.lock().unwrap();
                p.0 = self.shown;
                p.1.copy_from_slice(&self.rgba);
            }
            let mut l = self.shared.list.lock().unwrap();
            l.0.extend(ups);
            l.1 = Some((self.shown, f));
        }
        // (Android: the app in the back waits, but for a match.)
        #[cfg(target_os = "android")]
        if !online && crate::android::hidden() {
            while crate::android::hidden() && !self.shared.quit.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(50));
            }
            self.next = Instant::now();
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
        if !online {
            [b.ports[0], b.ports[1], b.ports[3]] = self.shared.ports.lock().unwrap().take();
        }
        !self.shared.quit.load(Ordering::Relaxed)
    }
}

/// A new CMOS has no credits: so many, at that frame (the boot has reset
/// and read them by then), and whenever there are fewer at the start.
const START_CREDITS: u16 = 30;
const CREDITS_AT: u64 = 1200;
/// Frames inside one rewrite before a button is pressed for the player (the
/// boot check's "any button to continue", of a new CMOS).
const PRESS_AFTER: u32 = 150;

/// The game thread: loads the machine (it is not Send, so it is made
/// here), says on `ready` whether that worked, then runs frames until
/// the window closes or the game stops.
fn run_game(opts: Arc<Opts>, shared: Arc<Shared>, ready: mpsc::Sender<Result<(), String>>) {
    // (Android: the ROM set asked for in the activity's picker, kept for next time.)
    #[cfg(target_os = "android")]
    let opts = if opts.zip.is_none() {
        let mut note = None;
        loop {
            let Some(z) = crate::android::pick_rom(note.as_deref()) else {
                let _ = ready.send(Err(String::new()));
                return;
            };
            match crate::rom_ok(&z) {
                Ok(()) => {
                    if let Some(p) = crate::config("rom.txt") {
                        let _ = std::fs::write(p, &z);
                    }
                    break Arc::new(Opts { zip: Some(z), ..(*opts).clone() });
                }
                Err(e) => note = Some(format!("That is not the set: {e}")),
            }
        }
    } else {
        opts
    };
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
    let pacer = Rc::new(RefCell::new(Pacer { shared: shared.clone(), opts: opts.clone(), audio, next: Instant::now(), rgba: vec![0; opts.picture_width() * HEIGHT * 4], prep, hud: Default::default(), shown: 0, inner: 0 }));
    let inner = pacer.clone();
    machine.board.on_inner_frame = Some(Box::new(move |b| {
        let mut p = inner.borrow_mut();
        let go = p.frame_done(b, Show::Game, false, None);
        p.inner += 1;
        if p.inner > PRESS_AFTER && b.frames < CREDITS_AT && p.inner / 8 % 2 == 1 {
            b.ports[0] &= !input::HP;
        }
        go
    }));
    machine.board.menu.online_here = true;
    let mut online = Online::new(opts.picture_width(), opts.server.clone());
    online.join = opts.join.clone().unwrap_or_default();
    let mut lobby_at = Instant::now();
    let mut checked = Instant::now();
    loop {
        pacer.borrow_mut().inner = 0;
        crate::update::frame(online.playing());
        // (An invited player goes there once the game has booted.)
        if !online.join.is_empty() && machine.board.frames > 450 && machine.board.game_state() == 1 {
            online.open(&mut machine);
        }
        let inputs = std::mem::take(&mut *shared.inputs.lock().unwrap());
        online.before(&mut machine, inputs, *shared.pads.lock().unwrap());
        shared.want_text.store(online.lobby.wants_text(), Ordering::Relaxed);
        let frame = online.frame(&mut machine, &mut || shared.ports.lock().unwrap().take());
        let whose = online.whose() as u8;
        if shared.whose.swap(whose, Ordering::Relaxed) != whose {
            // (What is held was for something else.)
            *shared.ports.lock().unwrap() = Default::default();
            machine.board.ports = [0xffff, 0xffff, machine.board.ports[2], 0xffff];
        }
        if frame != Frame::None || online.playing() {
            let note = online.note();
            let mut p = pacer.borrow_mut();
            let page = online.lobby.open && lobby_at.elapsed() > Duration::from_millis(30);
            let show = match frame {
                _ if page => {
                    lobby_at = Instant::now();
                    Show::Page(online.picture())
                }
                Frame::Ran if !online.lobby.open => Show::Game,
                _ => Show::Nothing,
            };
            if !p.frame_done(&mut machine.board, show, true, note.as_deref()) {
                break;
            }
            check(&online, &mut checked);
            continue;
        }
        if let Err(s) = machine.run_frame() {
            if !matches!(&s, umk3_port::native::machine::Stop::Panic { msg, .. } if msg == "stopped") {
                crate::report(&s, machine.board.frames);
                *shared.stopped.lock().unwrap() = Some(format!("{s:?}"));
            }
            break;
        }
        // (The lobby is over the menu, which goes on under it: about 30
        // pictures a second.)
        let show = match online.lobby.open {
            true if lobby_at.elapsed() > Duration::from_millis(30) => {
                lobby_at = Instant::now();
                Show::Page(online.picture())
            }
            true => Show::Nothing,
            false => Show::Game,
        };
        if !pacer.borrow_mut().frame_done(&mut machine.board, show, false, None) {
            break;
        }
    }
    // (Closed in a match: that CMOS is the match's.)
    if !online.playing() {
        crate::save_cmos_board(&machine.board, &opts);
    }
}

/// UMK3_NETSTATS=1: how a match goes, every few seconds (stderr).
fn check(online: &Online, at: &mut Instant) {
    if at.elapsed() < Duration::from_secs(5) || std::env::var_os("UMK3_NETSTATS").is_none() {
        return;
    }
    *at = Instant::now();
    if let Some((s, direct)) = online.stats() {
        eprintln!("match: direct {direct}, {s:?}");
    }
}

fn is_f(k: KeyCode) -> bool {
    matches!(k, KeyCode::F1 | KeyCode::F2 | KeyCode::F3 | KeyCode::F4 | KeyCode::F7 | KeyCode::F8 | KeyCode::F9 | KeyCode::F11)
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
    /// Whose the controls were.
    whose: u8,
    /// The pointer (window pixels).
    at: (f64, f64),
    stopped_shown: bool,
    error: Option<String>,
    /// The touch screen's controls, and whether they are shown (until a
    /// key or a pad is used; a touch shows them again).
    touch: crate::touch::Touch,
    touch_on: bool,
    /// Whether they are drawn now.
    touch_drawn: bool,
    /// Whether Android's keyboard was asked up.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    text_wanted: bool,
    /// The game thread's word that it started, when not waited for (Android).
    ready: Option<mpsc::Receiver<Result<(), String>>>,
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

    fn whose(&self) -> u8 {
        self.shared.whose.load(Ordering::Relaxed)
    }

    /// The pointer, over the lobby.
    fn point(&self, pressed: bool, wheel: i32) {
        let Some(w) = self.window.as_ref().filter(|_| self.whose() == Whose::Lobby as u8) else { return };
        // (Where Gpu::draw puts the picture.)
        let s = w.inner_size();
        #[cfg(target_os = "android")]
        let s = winit::dpi::PhysicalSize::new(s.width, s.height.saturating_sub(crate::android::keyboard_height()).max(1));
        let (w, h) = (s.width as f64, s.height as f64);
        let aspect = 4.0 / 3.0 * self.pw as f64 / 400.0;
        let (vw, vh) = if w > h * aspect { (h * aspect, h) } else { (w, w / aspect) };
        let x = (self.at.0 - (w - vw) / 2.0) / vw * self.pw as f64;
        let y = (self.at.1 - (h - vh) / 2.0) / vh * HEIGHT as f64;
        let mut q = self.shared.inputs.lock().unwrap();
        // (Only where it is last.)
        if !pressed && wheel == 0 {
            q.retain(|i| !matches!(i, Input::Point(_, _, false, 0)));
        }
        q.push(Input::Point(x, y, pressed, wheel));
    }

    /// A key pressed or let go.
    fn key(&mut self, el: &ActiveEventLoop, k: KeyCode, pressed: bool, repeat: bool, text: String) {
        if pressed {
            let binding = *self.shared.bind.lock().unwrap();
            if let (Bind::Wait(slot), false) = (binding, repeat) {
                if k == KeyCode::Escape {
                    *self.shared.bind.lock().unwrap() = Bind::Done;
                } else if !input::Controls::is_pad(slot) {
                    self.bind(|c, s| c.set_key(s, &format!("{k:?}")));
                }
            } else if self.whose() != Whose::Game as u8 && !is_f(k) {
                // (Held, a key repeats only for the lobby's typing.)
                if !repeat || self.whose() == Whose::Lobby as u8 {
                    self.shared.inputs.lock().unwrap().push(Input::Key(format!("{k:?}"), text));
                }
            } else if k == KeyCode::Escape {
                el.exit();
            }
            if k == KeyCode::F11 && !repeat {
                if let Some(w) = &self.window {
                    w.set_fullscreen(if w.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) });
                }
            }
            if k == KeyCode::F3 && !repeat {
                open_report();
            }
            if k == KeyCode::F7 && !repeat {
                let v = (self.shared.filter.load(Ordering::Relaxed) + 1) % 3;
                self.shared.filter.store(v, Ordering::Relaxed);
            }
            if k == KeyCode::F8 && !repeat {
                let v = !self.shared.vector.load(Ordering::Relaxed);
                self.shared.vector.store(v, Ordering::Relaxed);
            }
            if k == KeyCode::F9 && !repeat {
                let v = !self.shared.use_list.load(Ordering::Relaxed);
                self.shared.use_list.store(v, Ordering::Relaxed);
            }
            self.keys.insert(k);
        } else {
            self.keys.remove(&k);
        }
        self.keys_changed();
    }

    /// A finger on the touch screen (window pixels): the controls, or the
    /// lobby's pointer.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    fn finger(&mut self, id: u64, phase: u8, at: [f32; 2]) {
        self.touch_on = true;
        if self.whose() == Whose::Lobby as u8 {
            self.at = (at[0] as f64, at[1] as f64);
            self.point(phase == 0, 0);
            return;
        }
        self.touch.finger(id, phase, at);
        self.keys_changed();
    }

    /// The touch controls' picture to the drawing thread, as it changes.
    fn draw_touch(&mut self) {
        let on = self.touch_on && self.whose() == Whose::Game as u8;
        if on != self.touch_drawn {
            self.touch_drawn = on;
            if !on {
                *self.shared.screen.lock().unwrap() = Some(None);
            } else {
                self.touch.redraw();
            }
        }
        if on {
            if let Some(p) = self.touch.picture() {
                *self.shared.screen.lock().unwrap() = Some(Some(p));
            }
        }
    }

    fn keys_changed(&self) {
        let whose = self.whose();
        if whose == Whose::Lobby as u8 || whose == Whose::Watch as u8 {
            self.shared.ports.lock().unwrap().set([0xffff; 3]);
            return;
        }
        let held: Vec<String> = self.keys.iter().map(|k| format!("{k:?}")).collect();
        let bits = if matches!(*self.shared.bind.lock().unwrap(), Bind::Wait(_)) {
            [0; 2]
        } else {
            let c = self.shared.controls.lock().unwrap();
            let mut bits = [0, 1].map(|n| {
                let (stick, buttons) = self.pads.raw(n);
                stick & input::STICK | c.pad_bits(n, buttons) | c.key_bits(n, |k| held.iter().any(|h| h == k))
            });
            bits[0] |= self.touch.bits();
            // Practice: a right stick moves the other side.
            if let Some(d) = self.shared.dummy.load(Ordering::Relaxed).checked_sub(1) {
                bits[d as usize % 2] |= (self.pads.raw(0).0 | self.pads.raw(1).0) >> input::RIGHT_STICK & input::STICK;
            }
            bits
        };
        // (Online one plays: player 1's keys, or any pad.)
        if whose == Whose::Match as u8 {
            let c = self.shared.controls.lock().unwrap();
            let pad = |n: usize| { let (s, b) = self.pads.raw(n); s & input::STICK | c.pad_bits(n, b) };
            let b = c.key_bits(0, |k| held.iter().any(|h| h == k)) | pad(0) | pad(1) | self.touch.bits();
            self.shared.ports.lock().unwrap().set(input::ports(b, 0, false, false));
            return;
        }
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
        while !self.shared.quit.load(Ordering::Relaxed) && !self.shared.draw_stop.load(Ordering::Relaxed) {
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
        if let Some(pic) = self.shared.screen.lock().unwrap().take() {
            g.screen_overlay(pic.as_ref().map(|(w, h, px)| (*w, *h, px.as_slice())));
        }
        let (ups, list) = {
            let mut l = self.shared.list.lock().unwrap();
            (std::mem::take(&mut l.0), l.1.take())
        };
        g.list.upload(&g.queue, ups);
        if let Some((n, f)) = list {
            if n != self.list_n {
                self.list_n = n;
                self.list_at = Instant::now();
                g.list.frame(f);
            }
        }
        let t = (self.list_at.elapsed().as_secs_f64() / FRAME_SECONDS).min(1.0) as f32;
        #[cfg(target_os = "android")]
        {
            g.inset = crate::android::keyboard_height() as f32;
        }
        g.filter = crate::gpu::Filter::from_index(self.shared.filter.load(Ordering::Relaxed));
        // (The lobby is drawn as wide as the picture.)
        let lobby = self.shared.whose.load(Ordering::Relaxed) == Whose::Lobby as u8;
        g.crop = if lobby || self.shared.wide.load(Ordering::Relaxed) { 0 } else { u32::MAX };
        // (No list: the picture.)
        g.draw_to(frame, true, t);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.render.is_some() {
            return;
        }
        // (Android: the window comes back with a new surface; a new
        // drawing thread starts with an empty atlas.)
        let again = self.window.is_some();
        let window = match self.window.clone() {
            Some(w) => w,
            None => {
                let attrs = Window::default_attributes().with_title("UMK3").with_inner_size(LogicalSize::new((600.0 * 4.0 / 3.0 * if self.shared.wide.load(Ordering::Relaxed) { self.pw as f64 / 400.0 } else { 1.0 }).round(), 600.0));
                match el.create_window(attrs) {
                    Ok(w) => Arc::new(w),
                    Err(e) => {
                        self.error = Some(format!("window: {e}"));
                        el.exit();
                        return;
                    }
                }
            }
        };
        self.shared.draw_stop.store(false, Ordering::Relaxed);
        if again {
            self.shared.atlas_lost.store(true, Ordering::Relaxed);
            *self.shared.hud.lock().unwrap() = None;
            self.touch_drawn = false;
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone())));
        let size = window.inner_size();
        self.touch.resize(size.width, size.height);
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
                self.touch.resize(s.width, s.height);
                self.touch_drawn = false;
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    let text = match &event.logical_key {
                        Key::Character(s) => s.to_string(),
                        Key::Named(NamedKey::Space) => " ".into(),
                        _ => String::new(),
                    };
                    self.key(el, k, event.state == ElementState::Pressed, event.repeat, text);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.at = (position.x, position.y);
                self.point(false, 0);
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => self.point(true, 0),
            WindowEvent::MouseWheel { delta, .. } => {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y as f64,
                    MouseScrollDelta::PixelDelta(p) => p.y,
                };
                if y != 0.0 {
                    self.point(false, y.signum() as i32);
                }
            }
            // (Keys let go of meanwhile are not heard of.)
            WindowEvent::Focused(false) => {
                self.keys.clear();
                self.keys_changed();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        // (Android: the game thread's start, not waited for.)
        if let Some(rx) = &self.ready {
            match rx.try_recv() {
                Ok(Ok(())) => self.ready = None,
                Ok(Err(e)) => {
                    if !e.is_empty() {
                        self.error = Some(e);
                    }
                    el.exit();
                    return;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    el.exit();
                    return;
                }
            }
        }
        #[cfg(target_os = "android")]
        for e in crate::android::take() {
            match e {
                crate::android::Event::Touch { id, phase, at } => self.finger(id, phase, at),
                crate::android::Event::Key { key, down, repeat, text } => {
                    self.touch_on = false;
                    self.key(el, key, down, repeat, text);
                }
                // (The device's keyboard types for the lobby.)
                crate::android::Event::Text { back, text } => {
                    if self.whose() != Whose::Game as u8 {
                        let mut q = self.shared.inputs.lock().unwrap();
                        for _ in 0..back {
                            q.push(Input::Key("Backspace".into(), String::new()));
                        }
                        for c in text.chars() {
                            q.push(if c == '\n' { Input::Key("Enter".into(), String::new()) } else { Input::Key(String::new(), c.to_string()) });
                        }
                    }
                }
            }
        }
        #[cfg(target_os = "android")]
        {
            let want = self.shared.want_text.load(Ordering::Relaxed) && self.whose() == Whose::Lobby as u8;
            if want != self.text_wanted {
                self.text_wanted = want;
                crate::android::want_text(want);
            }
        }
        if self.pads.poll() {
            self.touch_on = false;
            let raw = [self.pads.raw(0), self.pads.raw(1)];
            *self.shared.pads.lock().unwrap() = raw;
            let now = [raw[0].1, raw[1].1];
            let new = (now[0] & !self.pads_were[0]) | (now[1] & !self.pads_were[1]);
            self.pads_were = now;
            if new != 0 {
                self.bind(|c, s| c.set_button(s, new.trailing_zeros()));
            }
            self.keys_changed();
        }
        let whose = self.whose();
        if std::mem::replace(&mut self.whose, whose) != whose {
            self.keys_changed();
        }
        // (The program in place starts once the window has closed.)
        if crate::update::relaunching() {
            el.exit();
        }
        if self.render.as_ref().is_some_and(|t| t.is_finished()) {
            self.error = Some("drawing stopped".into());
            el.exit();
        }
        if !self.stopped_shown && self.shared.stopped.lock().unwrap().is_some() {
            self.stopped_shown = true;
            if let Some(w) = &self.window {
                w.set_title("UMK3 - stopped, see the terminal");
            }
            #[cfg(target_os = "android")]
            if let Some(why) = self.shared.stopped.lock().unwrap().clone() {
                crate::complain(&format!("The game stopped: {why}"));
            }
        }
        self.draw_touch();
        // (Keys come as events; gamepads are looked at this often, with
        // none only for one being plugged in.)
        let wait = if self.pads.any() { 2 } else if whose != 0 { 16 } else { 100 };
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(wait)));
    }

    /// Android: the app to the back, its surface going: the drawing thread
    /// ends with it (resumed starts another).
    fn suspended(&mut self, _el: &ActiveEventLoop) {
        self.shared.draw_stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.render.take() {
            let _ = t.join();
        }
        self.touch.clear();
        self.keys.clear();
        self.keys_changed();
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
        wide: AtomicBool::new(wide_saved()),
        difficulty: AtomicU8::new((difficulty_saved() + 1) as u8),
        dummy: AtomicU8::new(0),
        controls: Mutex::new(controls_file().and_then(|p| std::fs::read_to_string(p).ok()).map_or_else(Default::default, |t| input::Controls::from_text(&t))),
        bind: Default::default(),
        hud: Mutex::new(None),
        whose: AtomicU8::new(0),
        inputs: Default::default(),
        pads: Default::default(),
        list: Mutex::new((Vec::new(), None)),
        draw_stop: AtomicBool::new(false),
        atlas_lost: AtomicBool::new(false),
        screen: Mutex::new(None),
        want_text: AtomicBool::new(false),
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
            crate::complain(&format!("game thread: {e}"));
            return ExitCode::FAILURE;
        }
    };
    // (Android: the window's loop at once, its callbacks answered while the
    // ROM set is asked for and loaded; the start is looked at there.)
    let ready = if cfg!(target_os = "android") {
        Some(rx)
    } else {
        if let Ok(Err(e)) | Err(e) = rx.recv().map_err(|e| e.to_string()) {
            crate::complain(&e);
            return ExitCode::FAILURE;
        }
        None
    };
    #[cfg(target_os = "android")]
    let el = {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        EventLoop::builder().with_android_app(crate::android::app()).build()
    };
    #[cfg(not(target_os = "android"))]
    let el = EventLoop::new();
    #[cfg(target_os = "android")]
    if let Ok(el) = &el {
        crate::android::set_waker(el.create_proxy());
    }
    let el = match el {
        Ok(el) => el,
        Err(e) => {
            crate::complain(&format!("event loop: {e}"));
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
        whose: 0,
        at: (0.0, 0.0),
        pw,
        stopped_shown: false,
        error: None,
        touch: Default::default(),
        touch_on: cfg!(target_os = "android"),
        touch_drawn: false,
        text_wanted: false,
        ready,
    };
    let r = el.run_app(&mut app);
    shared.quit.store(true, Ordering::Relaxed);
    let _ = game.join();
    if let Err(e) = r {
        crate::complain(&format!("event loop: {e}"));
        return ExitCode::FAILURE;
    }
    if let Some(e) = app.error {
        crate::complain(&e);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
