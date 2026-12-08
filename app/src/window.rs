//! The window: winit for events, wgpu to show the frame. The game's
//! picture (400 x 254, palette already applied on the CPU) is uploaded as
//! a texture each frame and drawn as one triangle, scaled with nearest
//! sampling to the largest 4:3 rectangle that fits.

use crate::input;
use crate::Opts;
use std::collections::HashSet;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};
use umk3_port::native::machine::{Machine, FRAME_SECONDS, HEIGHT, WIDTH};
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
}

impl Gpu {
    fn new(window: Arc<Window>) -> Result<Self, String> {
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
            size: wgpu::Extent3d { width: WIDTH as u32, height: HEIGHT as u32, depth_or_array_layers: 1 },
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
        Ok(Gpu { window, surface, device, queue, config, pipeline, texture, bind })
    }

    fn resize(&mut self, w: u32, h: u32) {
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    fn draw(&mut self, rgba: &[u8]) {
        self.queue.write_texture(
            self.texture.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(WIDTH as u32 * 4), rows_per_image: Some(HEIGHT as u32) },
            wgpu::Extent3d { width: WIDTH as u32, height: HEIGHT as u32, depth_or_array_layers: 1 },
        );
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
            // The largest 4:3 rectangle in the window, centred.
            let (w, h) = (self.config.width as f32, self.config.height as f32);
            let (vw, vh) = if w * 3.0 > h * 4.0 { (h * 4.0 / 3.0, h) } else { (w, w * 3.0 / 4.0) };
            pass.set_viewport((w - vw) / 2.0, (h - vh) / 2.0, vw, vh, 0.0, 1.0);
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([enc.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}

struct App {
    opts: Opts,
    machine: Machine,
    gpu: Option<Gpu>,
    keys: HashSet<KeyCode>,
    rgba: Vec<u8>,
    next: Instant,
    frame: u64,
    /// Sound output (None: no device, or no sound ROM).
    audio: Option<crate::audio::Audio>,
    stopped: bool,
    error: Option<String>,
}

impl App {
    fn pad(&self, map: &[(KeyCode, u16)]) -> u16 {
        map.iter().filter(|(k, _)| self.keys.contains(k)).fold(0, |a, (_, b)| a | b)
    }

    /// Inputs, one frame of the game, the picture.
    fn step(&mut self) {
        let [a, b, c] = input::ports(self.pad(&input::P1), self.pad(&input::P2), self.keys.contains(&KeyCode::F2), self.keys.contains(&KeyCode::F3));
        let p = &mut self.machine.board.ports;
        (p[0], p[1], p[3]) = (a, b, c);
        if !self.stopped {
            if let Err(s) = self.machine.run_frame() {
                crate::report(&s, self.frame);
                self.stopped = true;
                if let Some(g) = &self.gpu {
                    g.window.set_title("UMK3 (native) - stopped, see the terminal");
                }
            }
            self.frame += 1;
            let s = std::mem::take(&mut self.machine.board.sound.samples);
            if let Some(a) = self.audio.as_mut() {
                a.push(&s, umk3_port::native::dcs::SAMPLE_RATE as f64);
            }
            // CMOS to disk every 5 s or so.
            if self.frame % 274 == 0 {
                crate::save_cmos(&self.machine, &self.opts);
            }
        }
        self.machine.board.scanout(&mut self.rgba);
        if let Some(g) = self.gpu.as_mut() {
            g.draw(&self.rgba);
        }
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
        match Gpu::new(window) {
            Ok(g) => self.gpu = Some(g),
            Err(e) => {
                self.error = Some(format!("wgpu: {e}"));
                el.exit();
                return;
            }
        }
        self.next = Instant::now();
        el.set_control_flow(ControlFlow::WaitUntil(self.next));
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                if let Some(g) = self.gpu.as_mut() {
                    g.resize(s.width, s.height);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            if k == KeyCode::Escape {
                                el.exit();
                            }
                            self.keys.insert(k);
                        }
                        ElementState::Released => {
                            self.keys.remove(&k);
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(g) = &self.gpu {
                    let _ = g;
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if now < self.next {
            el.set_control_flow(ControlFlow::WaitUntil(self.next));
            return;
        }
        let fast = self.keys.contains(&KeyCode::Tab);
        let period = Duration::from_secs_f64(FRAME_SECONDS);
        // Fast-forward: as many frames as fit in one display frame.
        let n = if fast { 8 } else { 1 };
        for _ in 0..n {
            self.step();
        }
        self.next += period;
        if self.next < now {
            self.next = now + period;
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
}

pub fn play(opts: Opts) -> ExitCode {
    let machine = match crate::load(&opts) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let audio = if machine.board.sound.dcs.is_some() {
        crate::audio::Audio::open().map_err(|e| eprintln!("sound: {e}")).ok()
    } else {
        None
    };
    let el = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("event loop: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut app = App {
        opts,
        machine,
        gpu: None,
        keys: HashSet::new(),
        rgba: vec![0; WIDTH * HEIGHT * 4],
        next: Instant::now(),
        frame: 0,
        audio,
        stopped: false,
        error: None,
    };
    if let Err(e) = el.run_app(&mut app) {
        eprintln!("event loop: {e}");
        return ExitCode::FAILURE;
    }
    crate::save_cmos(&app.machine, &app.opts);
    if let Some(e) = app.error {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
