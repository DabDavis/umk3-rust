//! The wgpu side of the window, native and in the browser: the CPU
//! picture as one texture, or the display list ([`crate::listgpu`]),
//! scaled to the largest rectangle of the picture's shape.

use umk3_port::native::machine::{HEIGHT, WIDTH};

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

pub struct Gpu {
    /// Called just before each present (winit's pre_present_notify).
    notify: Option<Box<dyn Fn() + Send>>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    pub queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    texture: wgpu::Texture,
    bind: wgpu::BindGroup,
    /// The picture's width (WIDTH, or wider for wide screen).
    pw: u32,
    /// The render target's format (sRGB).
    format: wgpu::TextureFormat,
    pub list: crate::listgpu::ListGpu,
    /// The adapter and its backend, for the page's status line.
    adapter: String,
}

impl Gpu {
    /// On `target` (a window, a canvas) of `size` pixels.
    pub async fn new(
        instance: wgpu::Instance,
        target: wgpu::SurfaceTarget<'static>,
        size: (u32, u32),
        pw: u32,
        notify: Option<Box<dyn Fn() + Send>>,
    ) -> Result<Self, String> {
        let surface = instance.create_surface(target).map_err(|e| e.to_string())?;
        let adapter = (instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }).await)
        .map_err(|e| e.to_string())?;
        let (device, queue) = (adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("umk3"),
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }).await)
        .map_err(|e| e.to_string())?;

        let caps = surface.get_capabilities(&adapter);
        // An sRGB target (the picture's texture is sRGB): the surface's own
        // sRGB format, or (WebGPU's canvas has none) an sRGB view of it.
        let srgb = caps.formats.iter().copied().find(|f| f.remove_srgb_suffix() != *f);
        let (surface_format, format) = match srgb {
            Some(f) => (f, f),
            None => (caps.formats[0], caps.formats[0].add_srgb_suffix()),
        };
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.0.max(1),
            height: size.1.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            // (A press shows one refresh sooner than with 2.)
            desired_maximum_frame_latency: 1,
            alpha_mode: caps.alpha_modes[0],
            view_formats: if format != surface_format { vec![format] } else { vec![] },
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
        let info = adapter.get_info();
        let adapter = format!("{} ({:?})", info.name, info.backend);
        Ok(Gpu { adapter, notify, surface, device, queue, config, pipeline, texture, bind, pw, format, list })
    }

    pub fn adapter_name(&self) -> &str {
        &self.adapter
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    /// A new CPU picture.
    pub fn upload(&mut self, rgba: &[u8]) {
        self.queue.write_texture(
            self.texture.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.pw * 4), rows_per_image: Some(HEIGHT as u32) },
            wgpu::Extent3d { width: self.pw, height: HEIGHT as u32, depth_or_array_layers: 1 },
        );
    }

    /// Draws the list (sprites `t` of the way from the last frame) if
    /// there is one and `use_list`, else the CPU picture.
    pub fn draw(&mut self, use_list: bool, t: f32) {
        if let Some(f) = self.acquire() {
            self.draw_to(f, use_list, t);
        }
    }

    /// The surface's next picture to draw into; in a window this waits
    /// for the display, so what is drawn is best looked up after it.
    pub fn acquire(&mut self) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => Some(f),
            _ => {
                self.surface.configure(&self.device, &self.config);
                None
            }
        }
    }

    /// [`Gpu::draw`] into an acquired picture, and shows it.
    pub fn draw_to(&mut self, frame: wgpu::SurfaceTexture, use_list: bool, t: f32) {
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(self.format), ..Default::default() });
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
        if let Some(n) = &self.notify {
            n();
        }
        self.queue.present(frame);
    }
}

