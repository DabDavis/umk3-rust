//! crop IN.png OUT.png X Y W H [ZOOM]: cut a box out, nearest-zoomed.
use std::path::Path;
use umk3_vector::Img;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let img = Img::read(Path::new(&a[1])).unwrap();
    let n: Vec<u32> = a[3..].iter().map(|s| s.parse().unwrap()).collect();
    let (x0, y0, w, h, z) = (n[0], n[1], n[2], n[3], *n.get(4).unwrap_or(&1));
    let mut c = Img::new(w, h);
    for y in 0..h { for x in 0..w {
        let (sx, sy) = (x0 + x, y0 + y);
        if sx < img.w && sy < img.h {
            let s = ((sy * img.w + sx) * 4) as usize; let d = ((y * w + x) * 4) as usize;
            c.rgba[d..d + 4].copy_from_slice(&img.rgba[s..s + 4]);
        }
    }}
    let c = c.nearest(z);
    Img::row(&[&c], [70, 70, 90], 0).write(Path::new(&a[2])).unwrap();
}
