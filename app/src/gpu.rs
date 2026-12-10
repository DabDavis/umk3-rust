//! The wgpu side of the window, native and in the browser: the CPU
//! picture as one texture, or the display list ([`crate::listgpu`]),
//! scaled with even pixels to the largest rectangle of the picture's
//! shape, or by whole numbers ([`fit`]).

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

// The mean of what the screen pixel covers of the source, exactly (up to 2
// source pixels a side: 3 of them touched), so every source pixel looks the
// same size and only the screen pixels on a border between two are mixed.
@fragment
fn fs(i: Out) -> @location(0) vec4<f32> {
    let dim = vec2<f32>(textureDimensions(tex));
    let r = clamp(fwidth(i.uv) * dim, vec2<f32>(0.001), vec2<f32>(2.0));
    let a = i.uv * dim - r * 0.5;
    let n = floor(a);
    let w0 = min(n + 1.0 - a, r);
    let w1 = clamp(r - w0, vec2<f32>(0.0), vec2<f32>(1.0));
    let w2 = max(r - w0 - w1, vec2<f32>(0.0));
    // The first two with one linear sample, the third with another.
    let pa = (n + 0.5 + w1 / (w0 + w1)) / dim;
    let pb = (n + 2.5) / dim;
    let wb = w2 / r;
    let wa = 1.0 - wb;
    return textureSampleLevel(tex, smp, pa, 0.0) * wa.x * wa.y
        + textureSampleLevel(tex, smp, vec2<f32>(pb.x, pa.y), 0.0) * wb.x * wa.y
        + textureSampleLevel(tex, smp, vec2<f32>(pa.x, pb.y), 0.0) * wa.x * wb.y
        + textureSampleLevel(tex, smp, pb, 0.0) * wb.x * wb.y;
}
"#;

/// Where the picture goes in the window (x, y, width, height) and how many
/// screen pixels (or, when not `whole`, offscreen pixels) make one of its.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub rect: [u32; 4],
    pub k: [u32; 2],
    /// `k` is exactly the rectangle over the picture.
    pub whole: bool,
}

/// The place of a picture `pw` columns wide in a window `w` x `h`. The
/// largest rectangle of its shape, centred (400 columns fill 4:3, as on the
/// cabinet's monitor); with `integer`, the largest whole number of screen
/// pixels per row and the columns nearest the shape, if any fit.
pub fn fit(w: u32, h: u32, pw: u32, integer: bool) -> Fit {
    const ROWS: u32 = HEIGHT as u32;
    let place = |vw: u32, vh: u32, k, whole| Fit { rect: [(w - vw) / 2, (h - vh) / 2, vw, vh], k, whole };
    // A pixel's width over its height.
    let shape = 4.0 / 3.0 * ROWS as f32 / WIDTH as f32;
    if integer {
        for ky in (1..=h / ROWS).rev() {
            let kx = ((ky as f32 * shape).round() as u32).max(1);
            if kx * pw <= w {
                return place(kx * pw, ky * ROWS, [kx, ky], true);
            }
        }
    }
    let aspect = pw as f32 / ROWS as f32 * shape;
    let (wf, hf) = (w as f32, h as f32);
    let (vw, vh) = if wf > hf * aspect { (hf * aspect, hf) } else { (wf, wf / aspect) };
    let (vw, vh) = ((vw.round() as u32).clamp(1, w), (vh.round() as u32).clamp(1, h));
    let near = |v: u32, p: u32| {
        let s = v as f32 / p as f32;
        if s > 1.0 { (s.round() as u32).max(2) } else { 1 }
    };
    let k = [near(vw, pw), near(vh, ROWS)];
    place(vw, vh, k, (k[0] * pw, k[1] * ROWS) == (vw, vh))
}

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
    /// Whole-number pixels, with borders (else even ones, filling the window).
    pub integer: bool,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// What the list is drawn into when the window is no whole number of
    /// times the picture: its size, view and bind group.
    off: Option<([u32; 2], wgpu::TextureView, wgpu::BindGroup)>,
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
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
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
        let bind = bind_group(&device, &layout, &view, &sampler);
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
        Ok(Gpu { adapter, notify, surface, device, queue, config, pipeline, texture, bind, pw, format, list, integer: false, layout, sampler, off: None })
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
        let fit = fit(self.config.width, self.config.height, self.pw, self.integer);
        let use_list = use_list && self.list.ready();
        // The list at a whole number of times the picture, shrunk or grown
        // to the window after. (Vector mode's outlines are cut at the
        // window's own resolution: straight into it.)
        let size = [fit.k[0] * self.pw, fit.k[1] * HEIGHT as u32];
        let max = self.device.limits().max_texture_dimension_2d;
        let off = use_list && !fit.whole && !self.list.vector() && size[0] <= max && size[1] <= max;
        if off {
            self.offscreen(size);
            let (_, v, _) = self.off.as_ref().unwrap();
            let mut pass = begin(&mut enc, v);
            self.list.draw(&self.queue, &mut pass, t, Some(fit.k));
        }
        {
            let mut pass = begin(&mut enc, &view);
            let [x, y, vw, vh] = fit.rect.map(|v| v as f32);
            pass.set_viewport(x, y, vw, vh, 0.0, 1.0);
            if use_list && !off {
                self.list.draw(&self.queue, &mut pass, t, fit.whole.then_some(fit.k));
            } else {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, if off { &self.off.as_ref().unwrap().2 } else { &self.bind }, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
        if let Some(n) = &self.notify {
            n();
        }
        self.queue.present(frame);
    }

    /// Makes [`Gpu::off`] that size.
    fn offscreen(&mut self, size: [u32; 2]) {
        if self.off.as_ref().is_some_and(|o| o.0 == size) {
            return;
        }
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("list picture"),
            size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = bind_group(&self.device, &self.layout, &view, &self.sampler);
        self.off = Some((size, view, bind));
    }
}

fn bind_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, view: &wgpu::TextureView, sampler: &wgpu::Sampler) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
        ],
    })
}

/// A pass into `view`, cleared to black.
fn begin<'a>(enc: &'a mut wgpu::CommandEncoder, view: &wgpu::TextureView) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits() {
        let f = |w, h, pw, i| fit(w, h, pw, i);
        assert_eq!(f(1920, 1080, 534, true), Fit { rect: [159, 32, 1602, 1016], k: [3, 4], whole: true });
        assert_eq!(f(2560, 1440, 534, true).k, [4, 5]);
        assert_eq!(f(3840, 2160, 534, true), Fit { rect: [51, 64, 3738, 2032], k: [7, 8], whole: true });
        let e = f(1920, 1080, 534, false);
        assert_eq!((e.rect[2], e.rect[3], e.k, e.whole), (1920, 1079, [4, 4], false));
        // Too small for whole pixels; a phone held upright.
        assert!(!f(300, 200, 400, true).whole);
        assert_eq!(f(1080, 2200, 534, true).k, [2, 2]);
        // Never past the window.
        for w in (1..2000).step_by(37) {
            for h in (1..1300).step_by(29) {
                for i in [false, true] {
                    let [x, y, vw, vh] = f(w, h, 534, i).rect;
                    assert!(x + vw <= w && y + vh <= h);
                }
            }
        }
    }
}
