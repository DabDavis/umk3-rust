//! Where a frame's time goes, as the window and the browser spend it.
//!   perf cpu INPUTS MARGIN FRAMES [--nolazy] [--nosound]
//!   perf gpu INPUTS MARGIN FRAME WxH [OUT.ppm]
//!     (frame FRAME of the game drawn over and over, each filter; OUT.N.ppm: the pictures)

use std::time::Instant;
use umk3::{gpu, listgpu, script, Opts};

fn pct(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * p) as usize]
}

fn main() {
    umk3::quiet_panics();
    let a: Vec<String> = std::env::args().collect();
    let has = |f: &str| a.iter().any(|x| x == f);
    let b = |f: &str| format!("../umk3/build/{f}");
    let snd = if has("--nosound") { "none".into() } else { b("umk3_snd.bin") };
    let margin: usize = a[3].parse().unwrap();
    let frames: u64 = a[4].parse().unwrap();
    let o = Opts { zip: None, prog: b("umk3_l12_prog.bin"), gfx: b("umk3_l12_gfx.bin"), snd, cmos: None, cmos_init: Some(b("play_cmos.bin")), wide: margin, exact: false, filter: 0, vector: false, vector_cache: None, patch: None, server: None, join: None };
    let mut m = umk3::load(&o).unwrap();
    m.board.lists = true;
    m.board.early = true;
    m.board.set_lazy(!has("--nolazy"));
    let mut s = script::Script::load(&a[2]).unwrap();
    let mut prep = listgpu::Prep::default();
    let mut rgba = vec![0u8; m.board.picture_width() * 254 * 4];
    let mut t = [vec![], vec![], vec![], vec![]];
    let mut all: Vec<listgpu::Upload> = vec![];
    let (mut last, mut prev) = (None, None);
    let mut unlisted = 0;
    let mut slow = vec![];
    let gpu_mode = a[1] == "gpu";
    let t0 = Instant::now();
    for f in 0..frames {
        if let Some(p) = s.at(f) {
            (m.board.ports[0], m.board.ports[1], m.board.ports[3]) = (p[0], p[1], p[2]);
        }
        let t0 = Instant::now();
        m.run_frame().unwrap();
        let t1 = Instant::now();
        let mut ups = vec![];
        let l = prep.prepare(&m.board, &mut ups);
        let t2 = Instant::now();
        if l.is_none() || has("--nolazy") {
            unlisted += l.is_none() as u32;
            m.board.scanout(&mut rgba);
        }
        let t3 = Instant::now();
        m.board.sound.samples.clear();
        for (v, d) in t.iter_mut().zip([t1 - t0, t2 - t1, t3 - t2, t3 - t0]) {
            v.push(d.as_secs_f64() * 1e3);
        }
        if (t3 - t0).as_millis() >= 4 {
            slow.push((f, (t3 - t0).as_millis()));
        }
        if gpu_mode {
            if ups.iter().any(|u| matches!(u, listgpu::Upload::Reset)) {
                all.clear();
            }
            all.extend(ups);
            prev = last.take();
            last = l;
        }
    }
    println!("{frames} frames {:.2} s, {unlisted} without a list", t0.elapsed().as_secs_f64());
    for (n, v) in ["board", "prepare", "scanout", "all"].iter().zip(&mut t) {
        println!("  {n:8} mean {:.3}  p50 {:.3}  p99 {:.3}  max {:.2} ms", v.iter().sum::<f64>() / v.len() as f64, pct(v, 0.5), pct(v, 0.99), pct(v, 1.0));
    }
    println!("  slow: {:?}", slow);
    if !gpu_mode {
        return;
    }
    let (w, h) = a[5].split_once('x').unwrap();
    let (w, h): (u32, u32) = (w.parse().unwrap(), h.parse().unwrap());
    let mut g = gpu::Gpu::offscreen((w, h), m.board.picture_width() as u32).unwrap();
    println!("{} {w}x{h}, {} quads", g.adapter_name(), last.as_ref().map_or(0, |l| l.quads.len()));
    g.list.upload(&g.queue, all);
    g.list.frame(prev);
    g.list.frame(last);
    let tex = g.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&Default::default());
    for (n, filter) in [gpu::Filter::Off, gpu::Filter::Soft, gpu::Filter::Crt].into_iter().enumerate() {
        g.filter = filter;
        let (mut cpu, mut all) = (vec![], vec![]);
        for i in 0..300 {
            let t0 = Instant::now();
            g.fresh_glow();
            g.draw_view(&view, true, (i % 10) as f32 / 10.0);
            let t1 = Instant::now();
            g.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            if i >= 60 {
                cpu.push((t1 - t0).as_secs_f64() * 1e3);
                all.push(t0.elapsed().as_secs_f64() * 1e3);
            }
        }
        println!("  {filter:?}: submit p50 {:.3} ms, done p50 {:.3}  p90 {:.3} ms", pct(&mut cpu, 0.5), pct(&mut all, 0.5), pct(&mut all, 0.9));
        if let Some(p) = a.get(6) {
            for (k, t) in [1.0f32, 0.4].into_iter().enumerate() {
                g.fresh_glow();
                g.draw_view(&view, true, t);
                let row = (w * 4).div_ceil(256) * 256;
                let buf = g.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
                let mut enc = g.device.create_command_encoder(&Default::default());
                enc.copy_texture_to_buffer(tex.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } }, tex.size());
                g.queue.submit([enc.finish()]);
                buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
                g.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                let d = buf.slice(..).get_mapped_range().unwrap();
                let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                for y in 0..h as usize {
                    out.extend(d[y * row as usize..][..w as usize * 4].chunks(4).flat_map(|c| [c[2], c[1], c[0]]));
                }
                std::fs::write(format!("{p}.{n}.{k}.ppm"), out).unwrap();
            }
        }
    }
}
