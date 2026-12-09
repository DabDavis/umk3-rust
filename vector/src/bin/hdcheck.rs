//! hdcheck IN.png OUT.png: hd_texels, drawn back at 4x, 8x (crops).
use std::path::Path;
use umk3_vector::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let img = Img::read(Path::new(&a[1])).unwrap();
    let (idx, pal) = indexed(&img);
    let pal8: Vec<[u8; 3]> = pal.iter().map(|c| c.map(|v| v as u8)).collect();
    let idx: Vec<u16> = idx.iter().map(|v| v.map_or(0xffff, |v| v.min(255))).collect();
    let t = std::time::Instant::now();
    let hd = hd_texels(img.w, img.h, &idx, &pal8);
    eprintln!("{}x{} -> {}x{} in {:?}", img.w, img.h, hd.w, hd.h, t.elapsed());
    let r1 = hd_render(&hd, &pal8, 1.0);
    let r2 = hd_render(&hd, &pal8, 2.0);
    let r05 = hd_render(&hd, &pal8, 0.25);
    r1.write(Path::new(&format!("{}.x4.png", a[2]))).unwrap();
    r2.write(Path::new(&format!("{}.x8.png", a[2]))).unwrap();
    Img::row(&[&img, &r05], [70, 70, 90], 4).write(Path::new(&format!("{}.x1.png", a[2]))).unwrap();
}
