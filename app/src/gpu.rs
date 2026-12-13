//! The wgpu side of the window, native and in the browser: the CPU
//! picture as one texture, or the display list ([`crate::listgpu`]),
//! scaled to the largest rectangle of the picture's shape, its pixels hard
//! or smoothed ([`Filter`]).

use umk3_port::native::machine::{HEIGHT, WIDTH};

const SHADER: &str = r#"
struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> Out {
    // One triangle covering the viewport; the instance is how much of the
    // picture is left out on each side (in 65536ths: 4:3 of a wide one).
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    let c = f32(k) / 65536.0;
    var o: Out;
    o.pos = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2<f32>(c + p.x * (1.0 - 2.0 * c), 1.0 - p.y);
    return o;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;

@fragment
fn fs(i: Out) -> @location(0) vec4<f32> {
    // The nearest texel, whatever the sampler.
    let dim = vec2<f32>(textureDimensions(tex));
    return textureSampleLevel(tex, smp, (floor(i.uv * dim) + 0.5) / dim, 0.0);
}

// How much of [a, a + r] texels n and n + 1 cover.
fn over(a: f32, r: f32, n: f32) -> vec2<f32> {
    return max(min(vec2<f32>(n + 1.0, n + 2.0), vec2<f32>(a + r)) - max(vec2<f32>(n, n + 1.0), vec2<f32>(a)), vec2<f32>(0.0));
}

// One texel row for each of the picture's lines: at a line's centre, the
// mean over a game pixel's width around the point (KX texels; two rows or
// one, between which the line's centre is). Sampled linearly, that is
// bilinear sampling of each sprite's own pixels, wherever the sprite is
// on the grid. Each linear sample is two texels.
const KX: f32 = 1.0;
@fragment
fn fs_lines(i: Out) -> @location(0) vec4<f32> {
    let dim = vec2<f32>(textureDimensions(tex));
    let a = i.uv.x * dim.x - KX * 0.5;
    let n = floor(a);
    var c = vec4<f32>(0.0);
    for (var x = 0; x < i32(ceil((KX + 1.0) * 0.5)); x++) {
        let nx = n + f32(x) * 2.0;
        let o = over(a, KX, nx);
        let w = o.x + o.y;
        c += textureSampleLevel(tex, smp, vec2<f32>((nx + 0.5 + o.y / max(w, 0.0001)) / dim.x, i.uv.y), 0.0) * w;
    }
    return c / KX;
}

@fragment
fn fs_show(i: Out) -> @location(0) vec4<f32> {
    return textureSampleLevel(tex, smp, i.uv, 0.0);
}

// What glows: the bright of the softened picture, at the glow's size.
const GLOW_FROM: f32 = 0.38;
const GLOWS: f32 = 1.0; // how much of it
@fragment
fn fs_bright(i: Out) -> @location(0) vec4<f32> {
    let f = fwidth(i.uv);
    var c = vec3<f32>(0.0);
    for (var n = 0; n < 8; n++) {
        let o = (vec2<f32>(f32(n % 4), f32(n / 4) * 2.0 + 0.5) - 1.5) / 4.0;
        let s = textureSampleLevel(tex, smp, i.uv + o * f, 0.0).rgb;
        let m = max(s.r, max(s.g, s.b));
        c += s * max(m - GLOW_FROM, 0.0) / max(m * (1.0 - GLOW_FROM), 0.001);
    }
    return vec4<f32>(c / 8.0 * GLOWS, 1.0);
}

fn blur(uv: vec2<f32>, d: vec2<f32>) -> vec4<f32> {
    let step = d / vec2<f32>(textureDimensions(tex));
    // (Two texels a sample: exp(-n * n / 26), n to 8.)
    var c = textureSampleLevel(tex, smp, uv, 0.0).rgb * 0.112678;
    c += (textureSampleLevel(tex, smp, uv + step * 1.47119, 0.0).rgb + textureSampleLevel(tex, smp, uv - step * 1.47119, 0.0).rgb) * 0.205037;
    c += (textureSampleLevel(tex, smp, uv + step * 3.43310, 0.0).rgb + textureSampleLevel(tex, smp, uv - step * 3.43310, 0.0).rgb) * 0.140604;
    c += (textureSampleLevel(tex, smp, uv + step * 5.39578, 0.0).rgb + textureSampleLevel(tex, smp, uv - step * 5.39578, 0.0).rgb) * 0.071294;
    c += (textureSampleLevel(tex, smp, uv + step * 7.35964, 0.0).rgb + textureSampleLevel(tex, smp, uv - step * 7.35964, 0.0).rgb) * 0.026726;
    return vec4<f32>(c, 1.0);
}
@fragment
fn fs_blur_h(i: Out) -> @location(0) vec4<f32> { return blur(i.uv, vec2<f32>(1.0, 0.0)); }
@fragment
fn fs_blur_v(i: Out) -> @location(0) vec4<f32> { return blur(i.uv, vec2<f32>(0.0, 1.0)); }

// A tube: each of the picture's lines a beam, wider where brighter, seen
// through an aperture grille, with the glow over it.
const ROWS: f32 = 1.0; // the picture's lines
const LINE: f32 = 1.0; // screen pixels a line
const DOT: f32 = 1.0; // screen pixels a grille stripe
const GLOW: f32 = 0.30;
const MASK: f32 = 0.22;
@group(1) @binding(0) var glow: texture_2d<f32>;
@group(1) @binding(1) var glow_smp: sampler;
fn beam(x: f32, line: f32, y: f32) -> vec3<f32> {
    let c = textureSampleLevel(tex, smp, vec2<f32>(x, (line + 0.5) / ROWS), 0.0).rgb;
    let s = 0.30 + 0.17 * sqrt(c);
    let d = y - line - 0.5;
    return c * exp(-d * d / (2.0 * s * s));
}
@fragment
fn fs_crt(i: Out) -> @location(0) vec4<f32> {
    let y = i.uv.y * ROWS;
    let n = floor(y - 0.5);
    let lines = beam(i.uv.x, n, y) + beam(i.uv.x, n + 1.0, y);
    var c = lines * 1.18;
    // Too few screen pixels a line for a beam: no lines, not moire.
    if LINE < 3.5 {
        let plain = textureSampleLevel(tex, smp, i.uv, 0.0).rgb;
        c = mix(plain, c, smoothstep(2.0, 3.5, LINE));
    }
    let stripe = u32(i.pos.x / DOT) % 3u;
    let m = vec3<f32>(f32(stripe == 0u), f32(stripe == 1u), f32(stripe == 2u));
    c *= mix(vec3<f32>(1.0 - MASK), vec3<f32>(1.0), m) / (1.0 - MASK * 0.667);
    let g = textureSampleLevel(glow, glow_smp, i.uv, 0.0).rgb * GLOW;
    c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(1.0 - (1.0 - c) * (1.0 - g), 1.0);
}
"#;

/// How the picture's pixels are scaled up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    /// Hard pixels (the nearest).
    Off,
    /// Bilinear.
    Soft,
    /// As on a CRT: scanlines, a grille and a glow.
    Crt,
}

impl Filter {
    pub fn from_index(n: u8) -> Self {
        [Filter::Off, Filter::Soft, Filter::Crt][n as usize % 3]
    }
}

/// Offscreen pixels per game pixel at most, across and down: the steps
/// smooth motion moves in. (Down: fs_lines samples one place a line, so 2.)
const MAX_K: [u32; 2] = [4, 2];

/// How much of the glow there is outside the title: around bright words on
/// dark pages all of it is a cloud.
const GLOW_REST: f64 = 0.15;

/// A picture drawn into, then sampled from.
struct Target {
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

/// The filter's passes, for one window size.
struct Passes {
    /// The size on screen they were made for, and whether for vector mode.
    rect: [u32; 2],
    vector: bool,
    k: [u32; 2],
    /// The list, at `k` times the picture.
    big: Target,
    /// Softened: as wide as on screen, a row a line (vector mode: the
    /// list at the window's resolution).
    soft: Target,
    /// Softening `big`, and the CPU's picture (one texel a pixel).
    p_big: wgpu::RenderPipeline,
    p_cpu: wgpu::RenderPipeline,
    /// The overlay, over either.
    p_over: wgpu::RenderPipeline,
    /// The glow, and half blurred.
    glow: Target,
    glow_h: Target,
    p_bright: wgpu::RenderPipeline,
    /// The same outside the title.
    p_bright_rest: wgpu::RenderPipeline,
    p_blur_h: wgpu::RenderPipeline,
    p_blur_v: wgpu::RenderPipeline,
    p_crt: wgpu::RenderPipeline,
    p_show: wgpu::RenderPipeline,
    /// The game frame the glow was made from.
    glow_n: Option<u64>,
}

pub struct Gpu {
    /// Called just before each present (winit's pre_present_notify).
    notify: Option<Box<dyn Fn() + Send>>,
    /// (None: drawing only into textures, [`Gpu::offscreen`].)
    surface: Option<wgpu::Surface<'static>>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    texture: wgpu::Texture,
    bind: wgpu::BindGroup,
    /// The picture's width (WIDTH, or wider for wide screen).
    pw: u32,
    /// Columns of it left out on each side, at most the margins (wide
    /// screen turned off: u32::MAX).
    pub crop: u32,
    /// Pixels at the window's foot the picture keeps clear of (Android's keyboard).
    pub inset: f32,
    /// The render target's format (sRGB).
    format: wgpu::TextureFormat,
    pub list: crate::listgpu::ListGpu,
    pub filter: Filter,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pl: wgpu::PipelineLayout,
    pl2: wgpu::PipelineLayout,
    passes: Option<Passes>,
    /// What is laid over the foot of the picture, and whether it is.
    over: Option<(wgpu::Texture, wgpu::BindGroup, u32)>,
    over_on: bool,
    p_over: wgpu::RenderPipeline,
    /// What is laid over the whole window (the touch screen's controls), if anything.
    screen: Option<(wgpu::Texture, wgpu::BindGroup, [u32; 2])>,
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

        let mut g = Self::on(&adapter, device, queue, config, format, pw);
        (g.surface, g.notify) = (Some(surface), notify);
        Ok(g)
    }

    /// Without a window or canvas, its pictures `size` pixels: for
    /// [`Gpu::draw_view`] (measuring and checking).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn offscreen(size: (u32, u32), pw: u32) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("umk3"),
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let format = wgpu::TextureFormat::Bgra8UnormSrgb;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.0,
            height: size.1,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 1,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        Ok(Self::on(&adapter, device, queue, config, format, pw))
    }

    fn on(adapter: &wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue, config: wgpu::SurfaceConfiguration, format: wgpu::TextureFormat, pw: u32) -> Self {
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
        let pl = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: groups, ..Default::default() })
        };
        // (The second: a picture and its glow.)
        let (pl, pl2) = (pl(&[Some(&layout)]), pl(&[Some(&layout), Some(&layout)]));
        let p_over = pipeline(&device, &pl, format, "fs", &[], true);
        let pipeline = pipeline(&device, &pl, format, "fs", &[], false);
        let list = crate::listgpu::ListGpu::new(&device, format);
        let info = adapter.get_info();
        let adapter = format!("{} ({:?})", info.name, info.backend);
        Gpu { adapter, notify: None, surface: None, device, queue, config, pipeline, texture, bind, pw, crop: 0, format, list, filter: Filter::Crt, layout, sampler, pl, pl2, passes: None, over: None, over_on: false, p_over, screen: None, inset: 0.0 }
    }

    pub fn adapter_name(&self) -> &str {
        &self.adapter
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        if let Some(s) = &self.surface {
            s.configure(&self.device, &self.config);
        }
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

    /// What is laid over the last lines of the picture from now on (RGBA, as
    /// wide as the picture), if anything.
    pub fn overlay(&mut self, rgba: Option<&[u8]>) {
        self.over_on = rgba.is_some();
        let Some(rgba) = rgba else { return };
        let rows = rgba.len() as u32 / 4 / self.pw;
        let size = wgpu::Extent3d { width: self.pw, height: rows, depth_or_array_layers: 1 };
        if self.over.as_ref().is_none_or(|o| o.2 != rows) {
            let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("overlay"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            let bind = bind_group(&self.device, &self.layout, &view, &self.sampler);
            self.over = Some((tex, bind, rows));
        }
        let Some((tex, ..)) = &self.over else { return };
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.pw * 4), rows_per_image: Some(rows) };
        self.queue.write_texture(tex.as_image_copy(), rgba, layout, size);
    }

    /// What is laid over the whole window from now on (RGBA of `w` x `h`,
    /// stretched to it), if anything.
    pub fn screen_overlay(&mut self, pic: Option<(u32, u32, &[u8])>) {
        let Some((w, h, rgba)) = pic else {
            self.screen = None;
            return;
        };
        let size = wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 };
        if self.screen.as_ref().is_none_or(|o| o.2 != [w, h]) {
            let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("screen overlay"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            let bind = bind_group(&self.device, &self.layout, &view, &self.sampler);
            self.screen = Some((tex, bind, [w, h]));
        }
        let Some((tex, ..)) = &self.screen else { return };
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) };
        self.queue.write_texture(tex.as_image_copy(), rgba, layout, size);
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
        let surface = self.surface.as_ref()?;
        match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => Some(f),
            _ => {
                surface.configure(&self.device, &self.config);
                None
            }
        }
    }

    /// [`Gpu::draw`] into an acquired picture, and shows it.
    pub fn draw_to(&mut self, frame: wgpu::SurfaceTexture, use_list: bool, t: f32) {
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(self.format), ..Default::default() });
        self.draw_view(&view, use_list, t);
        if let Some(n) = &self.notify {
            n();
        }
        self.queue.present(frame);
    }

    /// [`Gpu::draw`] into a texture of the window's size and format.
    pub fn draw_view(&mut self, view: &wgpu::TextureView, use_list: bool, t: f32) {
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        // The largest rectangle of the picture's shape in the window,
        // centred: 400 columns fill 4:3, as on the cabinet's monitor.
        let (w, full_h) = (self.config.width as f32, self.config.height as f32);
        let h = (full_h - self.inset).max(1.0);
        let crop = self.crop.min(self.pw.saturating_sub(WIDTH as u32) / 2);
        let shown = (self.pw - 2 * crop) as f32;
        let aspect = 4.0 / 3.0 * shown / WIDTH as f32;
        let (vw, vh) = if w > h * aspect { (h * aspect, h) } else { (w, w / aspect) };
        // (The instance index the last pass leaves out the sides by.)
        let cut = (crop as f32 / self.pw as f32 * 65536.0).round() as u32;
        let use_list = use_list && self.list.ready();
        // (Vector mode smooths its own.)
        let vector = use_list && self.list.vector();
        let filter = if vector && self.filter == Filter::Soft { Filter::Off } else { self.filter };
        if filter != Filter::Off {
            self.make_passes([(vw * self.pw as f32 / shown).round().max(1.0) as u32, vh.round().max(1.0) as u32], vector);
        }
        // (The glow: once a game frame, however often the display draws.)
        let n = if use_list { self.list.n() } else { None };
        let ps = self.passes.as_mut().filter(|_| filter != Filter::Off);
        let glow_due = filter == Filter::Crt && ps.is_some_and(|p| n.is_none() || std::mem::replace(&mut p.glow_n, n) != n);
        let ps = self.passes.as_ref().filter(|_| filter != Filter::Off);
        // The overlay, over the picture just drawn at `at` (x, y, w, h).
        let over = self.over.as_ref().filter(|_| self.over_on);
        let lay = |pass: &mut wgpu::RenderPass, pipe: &wgpu::RenderPipeline, at: [f32; 4]| {
            let Some((_, bind, rows)) = over else { return };
            let h = at[3] * *rows as f32 / HEIGHT as f32;
            pass.set_viewport(at[0], at[1] + at[3] - h, at[2], h, 0.0, 1.0);
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        };
        if let Some(p) = ps {
            let rect = p.rect.map(|v| v as f32);
            if vector {
                let mut pass = begin(&mut enc, &p.soft.view);
                self.list.draw(&self.queue, &mut pass, t, None);
                lay(&mut pass, &self.p_over, [0.0, 0.0, rect[0], rect[1]]);
            } else {
                if use_list {
                    let mut pass = begin(&mut enc, &p.big.view);
                    self.list.draw(&self.queue, &mut pass, t, Some(p.k));
                }
                let mut pass = begin(&mut enc, &p.soft.view);
                pass.set_pipeline(if use_list { &p.p_big } else { &p.p_cpu });
                pass.set_bind_group(0, if use_list { &p.big.bind } else { &self.bind }, &[]);
                pass.draw(0..3, 0..1);
                lay(&mut pass, &p.p_over, [0.0, 0.0, rect[0], HEIGHT as f32]);
            }
            if filter == Filter::Crt && glow_due {
                let bright = if self.list.glow() { &p.p_bright } else { &p.p_bright_rest };
                for (to, pipe, from) in [(&p.glow, bright, &p.soft), (&p.glow_h, &p.p_blur_h, &p.glow), (&p.glow, &p.p_blur_v, &p.glow_h)] {
                    let mut pass = begin(&mut enc, &to.view);
                    pass.set_pipeline(pipe);
                    pass.set_bind_group(0, &from.bind, &[]);
                    pass.draw(0..3, 0..1);
                }
            }
        }
        {
            let mut pass = begin(&mut enc, view);
            pass.set_viewport((w - vw) / 2.0, (h - vh) / 2.0, vw, vh, 0.0, 1.0);
            match ps {
                Some(p) => {
                    pass.set_pipeline(if filter == Filter::Crt { &p.p_crt } else { &p.p_show });
                    pass.set_bind_group(0, &p.soft.bind, &[]);
                    if filter == Filter::Crt {
                        pass.set_bind_group(1, &p.glow.bind, &[]);
                    }
                    pass.draw(0..3, cut..cut + 1);
                }
                None if use_list => {
                    self.list.crop = crop as f32;
                    self.list.draw(&self.queue, &mut pass, t, None);
                    self.list.crop = 0.0;
                }
                None => {
                    pass.set_pipeline(&self.pipeline);
                    pass.set_bind_group(0, &self.bind, &[]);
                    pass.draw(0..3, cut..cut + 1);
                }
            }
            if ps.is_none() {
                lay(&mut pass, &self.p_over, [(w - vw) / 2.0, (h - vh) / 2.0, vw, vh]);
            }
            if let Some((_, bind, _)) = &self.screen {
                pass.set_viewport(0.0, 0.0, w, full_h, 0.0, 1.0);
                pass.set_pipeline(&self.p_over);
                pass.set_bind_group(0, bind, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
    }

    /// The next draw makes the glow again (for measuring).
    pub fn fresh_glow(&mut self) {
        if let Some(p) = self.passes.as_mut() {
            p.glow_n = None;
        }
    }

    /// Makes [`Gpu::passes`] for a picture of that size on screen.
    fn make_passes(&mut self, rect: [u32; 2], vector: bool) {
        if self.passes.as_ref().is_some_and(|p| p.rect == rect && p.vector == vector) {
            return;
        }
        let rows = HEIGHT as u32;
        let near = |n: usize, p: u32| ((rect[n] as f32 / p as f32).round() as u32).clamp(1, MAX_K[n]);
        let k = [near(0, self.pw), near(1, rows)];
        let target = |size: [u32; 2]| {
            let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("filter"),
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
            Target { view, bind }
        };
        // (The glow as wide on any screen: a texel about 1.5 game pixels.)
        let small = [self.pw * 2 / 3, rows * 2 / 3];
        let pipe = |f, c: &[(&str, f64)]| pipeline(&self.device, if f == "fs_crt" { &self.pl2 } else { &self.pl }, self.format, f, c, false);
        let p = Passes {
            rect,
            vector,
            glow_n: None,
            k,
            big: target([k[0] * self.pw, k[1] * rows]),
            soft: target([rect[0], if vector { rect[1] } else { rows }]),
            p_big: pipe("fs_lines", &[("KX", k[0] as f64)]),
            p_cpu: pipe("fs_lines", &[]),
            p_over: pipeline(&self.device, &self.pl, self.format, "fs_lines", &[], true),
            glow: target(small),
            glow_h: target(small),
            p_show: pipe("fs_show", &[]),
            p_bright: pipe("fs_bright", &[]),
            p_bright_rest: pipe("fs_bright", &[("GLOWS", GLOW_REST)]),
            p_blur_h: pipe("fs_blur_h", &[]),
            p_blur_v: pipe("fs_blur_v", &[]),
            p_crt: pipe("fs_crt", &[("ROWS", rows as f64), ("LINE", rect[1] as f64 / rows as f64), ("DOT", (rect[1] as f64 / 1080.0).round().max(1.0))]),
        };
        self.passes = Some(p);
    }
}

fn pipeline(device: &wgpu::Device, pl: &wgpu::PipelineLayout, format: wgpu::TextureFormat, fs: &str, constants: &[(&str, f64)], blend: bool) -> wgpu::RenderPipeline {
    let mut src = SHADER.to_string();
    for (n, v) in constants {
        src = src.replace(&format!("const {n}: f32 = 1.0;"), &format!("const {n}: f32 = {v:.4};"));
    }
    let shader = &device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(pl),
        vertex: wgpu::VertexState { module: shader, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fs),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: blend.then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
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
