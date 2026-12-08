//! The window: winit for events, wgpu to show the frame. The game's
//! picture (400 x 254, palette already applied on the CPU) is uploaded as
//! a texture each frame and drawn as one triangle, scaled with nearest
//! sampling to the largest 4:3 rectangle that fits.
//!
//! The game runs on its own thread ([`run_game`]), paced to the board's
//! frame rate, with the sound. It hands over each frame's picture and
//! reads the keys at every frame, also the frames that go by inside one
//! rewrite (the test menu polls its switches with interrupts off), so
//! the window keeps drawing whatever the game does.

use crate::input;
use crate::Opts;
use std::cell::RefCell;
use std::collections::HashSet;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use umk3_port::native::machine::{Board, FRAME_SECONDS, HEIGHT, WIDTH};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

const SHADER: &str = r#"
struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    // One triangle covering the viewport.
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Out;
    o.pos = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    return o;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;

@fragment
fn fs(i: Out) -> @location(0) vec4<f32> {
    return textureSample(tex, smp, i.uv);
}
"#;

struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    texture: wgpu::Texture,
    bind: wgpu::BindGroup,
    /// The picture's width (WIDTH, or wider for wide screen).
    pw: u32,
    list: crate::listgpu::ListGpu,
}

impl Gpu {
    fn new(window: Arc<Window>, pw: u32) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone())));
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("umk3"),
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;

        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| f.remove_srgb_suffix() != *f).unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("frame"),
            size: wgpu::Extent3d { width: pw, height: HEIGHT as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(format.into())],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let list = crate::listgpu::ListGpu::new(&device, format);
        Ok(Gpu { window, surface, device, queue, config, pipeline, texture, bind, pw, list })
    }

    fn resize(&mut self, w: u32, h: u32) {
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    /// A new CPU picture.
    fn upload(&mut self, rgba: &[u8]) {
        self.queue.write_texture(
            self.texture.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.pw * 4), rows_per_image: Some(HEIGHT as u32) },
            wgpu::Extent3d { width: self.pw, height: HEIGHT as u32, depth_or_array_layers: 1 },
        );
    }

    /// Draws the list (sprites `t` of the way from the last frame) if
    /// there is one and `use_list`, else the CPU picture.
    fn draw(&mut self, use_list: bool, t: f32) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            // The largest rectangle of the picture's shape in the window,
            // centred: 400 columns fill 4:3, as on the cabinet's monitor.
            let (w, h) = (self.config.width as f32, self.config.height as f32);
            let aspect = 4.0 / 3.0 * self.pw as f32 / WIDTH as f32;
            let (vw, vh) = if w > h * aspect { (h * aspect, h) } else { (w, w / aspect) };
            pass.set_viewport((w - vw) / 2.0, (h - vh) / 2.0, vw, vh, 0.0, 1.0);
            if use_list && self.list.ready() {
                self.list.draw(&self.queue, &mut pass, t);
            } else {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}

/// What the window and the game thread share.
struct Shared {
    /// Input ports 0, 1 and 3, packed 16 bits each.
    ports: AtomicU64,
    fast: AtomicBool,
    quit: AtomicBool,
    /// The latest picture and its frame number.
    picture: Mutex<(u64, Vec<u8>)>,
    /// Why the game stopped, once it has.
    stopped: Mutex<Option<String>>,
    /// Draw from the display list (F9 toggles).
    use_list: AtomicBool,
    /// Atlas changes not yet taken by the window, in order, and the latest
    /// game frame's list (frame number; None: not drawable). One lock, so
    /// the window never takes a list without the sprites it uses.
    list: Mutex<(Vec<crate::listgpu::Upload>, Option<(u64, Option<crate::listgpu::FrameData>)>)>,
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
}

impl Pacer {
    /// A frame went by: picture, sound, CMOS, wait for the frame's time,
    /// then the inputs for the next. False once the window has closed.
    fn frame_done(&mut self, b: &mut Board) -> bool {
        let s = std::mem::take(&mut b.sound.samples);
        if let Some(a) = self.audio.as_mut() {
            a.push(&s, umk3_port::native::dcs::SAMPLE_RATE as f64);
        }
        if b.frames % 274 == 0 {
            crate::save_cmos_board(b, &self.opts);
        }
        let fast = self.shared.fast.load(Ordering::Relaxed);
        if self.shared.use_list.load(Ordering::Relaxed) && (!fast || b.frames % 8 == 0) {
            let mut ups = Vec::new();
            let f = self.prep.prepare(b, &mut ups);
            let mut l = self.shared.list.lock().unwrap();
            l.0.extend(ups);
            l.1 = Some((b.frames, f));
        }
        // Fast-forward: show every 8th frame, do not wait.
        if !fast || b.frames % 8 == 0 {
            b.scanout(&mut self.rgba);
            let mut p = self.shared.picture.lock().unwrap();
            p.0 = b.frames;
            p.1.copy_from_slice(&self.rgba);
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
        let v = self.shared.ports.load(Ordering::Relaxed);
        (b.ports[0], b.ports[1], b.ports[3]) = (v as u16, (v >> 16) as u16, (v >> 32) as u16);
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
    let _ = ready.send(Ok(()));
    let pacer = Rc::new(RefCell::new(Pacer { shared: shared.clone(), opts: opts.clone(), audio, next: Instant::now(), rgba: vec![0; opts.picture_width() * HEIGHT * 4], prep: Default::default() }));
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
    shared: Arc<Shared>,
    pw: usize,
    gpu: Option<Gpu>,
    keys: HashSet<KeyCode>,
    pads: input::Pads,
    rgba: Vec<u8>,
    /// Frame number of the picture last uploaded.
    shown: u64,
    /// Frame number of the list last taken, and when it came.
    list_n: u64,
    list_at: Instant,
    stopped_shown: bool,
    error: Option<String>,
}

impl App {
    fn pad(&self, map: &[(KeyCode, u16)]) -> u16 {
        map.iter().filter(|(k, _)| self.keys.contains(k)).fold(0, |a, (_, b)| a | b)
    }

    fn keys_changed(&self) {
        let [a, b, c] = input::ports(self.pad(&input::P1) | self.pads.bits(0), self.pad(&input::P2) | self.pads.bits(1), self.keys.contains(&KeyCode::F2), self.keys.contains(&KeyCode::F3));
        self.shared.ports.store(a as u64 | (b as u64) << 16 | (c as u64) << 32, Ordering::Relaxed);
        self.shared.fast.store(self.keys.contains(&KeyCode::Tab), Ordering::Relaxed);
    }

    /// Takes the game's latest picture and list, and draws (once per
    /// display refresh: presenting waits for it).
    fn present(&mut self) {
        let Some(g) = self.gpu.as_mut() else { return };
        {
            let p = self.shared.picture.lock().unwrap();
            if p.0 != self.shown {
                self.shown = p.0;
                self.rgba.copy_from_slice(&p.1);
                drop(p);
                g.upload(&self.rgba);
            }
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
        let use_list = self.shared.use_list.load(Ordering::Relaxed);
        let t = (self.list_at.elapsed().as_secs_f64() / FRAME_SECONDS).min(1.0) as f32;
        g.draw(use_list, t);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gpu.is_some() {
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
        match Gpu::new(window, self.pw as u32) {
            Ok(g) => self.gpu = Some(g),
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
                if let Some(g) = self.gpu.as_mut() {
                    g.resize(s.width, s.height);
                    self.shown = u64::MAX;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            if k == KeyCode::Escape {
                                el.exit();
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
            self.keys_changed();
        }
        self.present();
        if !self.stopped_shown && self.shared.stopped.lock().unwrap().is_some() {
            self.stopped_shown = true;
            if let Some(g) = &self.gpu {
                g.window.set_title("UMK3 (native) - stopped, see the terminal");
            }
        }
        // Draw again at once: presenting waits for the display's refresh.
        el.set_control_flow(ControlFlow::Poll);
    }
}

pub fn play(opts: Opts) -> ExitCode {
    let pw = opts.picture_width();
    let shared = Arc::new(Shared {
        ports: AtomicU64::new(0xffff_ffff_ffff),
        fast: AtomicBool::new(false),
        quit: AtomicBool::new(false),
        picture: Mutex::new((0, vec![0; pw * HEIGHT * 4])),
        stopped: Mutex::new(None),
        use_list: AtomicBool::new(!opts.exact),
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
        shared: shared.clone(),
        gpu: None,
        keys: HashSet::new(),
        pads: input::Pads::new(),
        rgba: vec![0; pw * HEIGHT * 4],
        pw,
        shown: 0,
        list_n: 0,
        list_at: Instant::now(),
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
