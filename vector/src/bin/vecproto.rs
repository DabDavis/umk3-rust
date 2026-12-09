//! vecproto IN.png OUTDIR: nearest | vectorized | through palette texels.
//! vecproto --bench DIR: time every stage over all PNGs in DIR.
use std::path::Path;
use std::time::{Duration, Instant};
use umk3_vector::*;

fn bench(dir: &Path) {
    let mut tot = [Duration::ZERO; 5];
    let (mut n, mut px, mut worst) = (0, 0u64, (Duration::ZERO, String::new()));
    let mut list: Vec<_> = std::fs::read_dir(dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
    list.sort();
    for p in list {
        let img = match Img::read(&p) { Ok(i) => i, Err(_) => continue };
        let v = vectorize(&img);
        let (idx, pal) = indexed(&img);
        let t = Instant::now();
        let _ = encode_fast(&v.rgb, &v.cov, &idx, &pal, img.w, img.h, 4);
        let te = t.elapsed();
        let all = v.times.iter().sum::<Duration>() + te;
        if all > worst.0 { worst = (all, format!("{} {}x{}", p.display(), img.w, img.h)); }
        for i in 0..4 { tot[i] += v.times[i]; }
        tot[4] += te;
        n += 1;
        px += (img.w * img.h) as u64;
    }
    let s: Duration = tot.iter().sum();
    eprintln!("{n} pictures, {px} source px, total {s:?} ({:.2} us/px)", s.as_secs_f64() * 1e6 / px as f64);
    for (name, t) in ["trace", "fill", "rough", "inside", "encode"].iter().zip(tot) { eprintln!("  {name:7} {t:?}"); }
    eprintln!("  worst {:?} {}", worst.0, worst.1);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 3 && a[1] == "--bench" { return bench(Path::new(&a[2])); }
    if a.len() < 3 { eprintln!("usage: vecproto IN.png OUTDIR | --bench DIR"); std::process::exit(2); }
    let img = Img::read(Path::new(&a[1])).unwrap();
    let out = Path::new(&a[2]);
    std::fs::create_dir_all(out).unwrap();
    let stem = Path::new(&a[1]).file_stem().unwrap().to_string_lossy().to_string();
    let v = vectorize(&img);
    let (idx, pal) = indexed(&img);
    let t = Instant::now();
    let tx = encode_fast(&v.rgb, &v.cov, &idx, &pal, img.w, img.h, 4);
    let te = t.elapsed();
    let slow = decode(&encode(&v.rgb, &v.cov, &idx, &pal, img.w, img.h, 4), &pal, v.w, v.h);
    let hd = combine(&v.rgb, &v.cov, v.w, v.h);
    let pe = decode(&tx, &pal, v.w, v.h);
    eprintln!("{stem}: {}x{} colours={} loops={} trace/fill/rough/inside {:?} encode {te:?}; texel psnr {:.1} dB (slow encode {:.1} dB)",
        img.w, img.h, pal.len(), v.loops.len(), v.times, psnr(&hd, &pe), psnr(&hd, &slow));
    hd.write(&out.join(format!("{stem}_hd.png"))).unwrap();
    pe.write(&out.join(format!("{stem}_pal.png"))).unwrap();
    Img::row(&[&img.nearest(4), &hd, &pe], [70, 70, 90], 8).write(&out.join(format!("{stem}_cmp.png"))).unwrap();
    std::fs::write(out.join(format!("{stem}_outline.svg")), svg(&v.loops, img.w, img.h)).unwrap();
}
