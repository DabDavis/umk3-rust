//! The TMS34010's graphics instructions the game uses (the diagnostic
//! screens' text, boxes and lines): pixel transfers through `Mem`, with
//! the CPU's graphics registers (B0-B9 and the CONTROL, CONVDP, PSIZE I/O
//! registers) as the instructions read them. As MAME's core does them,
//! for the cases the game uses: replace pixel processing, transparency,
//! window clipping. FILL and PIXBLT follow the decomp's TMS34010 core
//! (rust/tms34010/src/gfx.rs, after MAME's 34010gfx.hxx) access for access.

use crate::ctx::Ctx;

const CONTROL: u32 = 0xC000_00B0;
const CONVDP: u32 = 0xC000_0140;
const PSIZE: u32 = 0xC000_0150;
const CONVSP: u32 = 0xC000_0130;

fn x(v: u32) -> i32 {
    v as u16 as i16 as i32
}
fn y(v: u32) -> i32 {
    (v >> 16) as u16 as i16 as i32
}
fn xy(x: i32, y: i32) -> u32 {
    (y as u16 as u32) << 16 | x as u16 as u32
}

impl<'m> Ctx<'m> {
    /// LMO Rs,Rd: the leftmost 1 bit's number, one's complement (31 - n);
    /// Z if Rs is 0 (then 0).
    pub fn lmo(&mut self, s: u32) -> u32 {
        let r = if s == 0 { 0 } else { s.leading_zeros() };
        self.put(crate::ctx::ST_Z, s == 0);
        r
    }

    /// Bits a pixel (PSIZE, rounded down to a power of two as the CPU does).
    fn psize(&mut self) -> u32 {
        const LOOKUP: [u32; 32] = [0, 0, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4];
        1 << LOOKUP[(self.rw(PSIZE) & 0x1f) as usize]
    }

    /// XY address to linear, destination side: (y << ~CONVDP) + x * psize + OFFSET.
    fn dxytol(&mut self, v: u32) -> u32 {
        let shift = !self.rw(CONVDP) & 0x1f;
        let ps = self.psize();
        ((y(v) as u32) << shift).wrapping_add((x(v) as u32).wrapping_mul(ps)).wrapping_add(self.b[4])
    }

    /// CVXYL Rs,Rd.
    pub fn cvxyl(&mut self, s: u32) -> u32 {
        self.dxytol(s)
    }

    /// Whether a pixel at XY `p` is drawn under the window mode (CONTROL
    /// bits 6-7; 3: clip to WSTART B5 - WEND B6).
    fn in_window(&mut self, p: u32) -> bool {
        if (self.rw(CONTROL) >> 6) & 3 != 3 {
            return true;
        }
        let (ws, we) = (self.b[5], self.b[6]);
        x(p) >= x(ws) && x(p) <= x(we) && y(p) >= y(ws) && y(p) <= y(we)
    }

    /// One pixel at XY `p`: replace, skipped if transparent (CONTROL bit 5)
    /// and 0. `colour` is a COLOR0/1 pattern (the pixel's bits are where
    /// the pixel sits in a long) or, with `direct`, the pixel itself.
    fn put_pixel(&mut self, p: u32, colour: u32, direct: bool) {
        if !self.in_window(p) {
            return;
        }
        let a = self.dxytol(p);
        let ps = self.psize();
        let v = if direct { colour } else { colour >> (a & 31) } & mask(ps);
        if v == 0 && self.rw(CONTROL) & 0x20 != 0 {
            return;
        }
        self.wf(a, ps, v);
    }

    /// PIXT Rs,*Rd.XY.
    pub fn pixt_xy(&mut self, d: u32, s: u32) {
        let ps = self.psize();
        self.put_pixel(d, s & mask(ps), true);
    }

    /// DRAV Rs,Rd: a COLOR1 pixel at Rd, then Rd += Rs (per half).
    pub fn drav(&mut self, s: u32, d: u32) -> u32 {
        let c1 = self.b[9];
        self.put_pixel(d, c1, false);
        xy(x(d) + x(s), y(d) + y(s))
    }

    /// Window clipping of a destination rectangle (MAME apply_window), the
    /// source address advanced past what is clipped off; V as the CPU sets it.
    fn clip(&mut self, srcbpp: u32, saddr: &mut u32, dst: &mut (i32, i32), dx: &mut i32, dy: &mut i32) {
        let wc = (self.rw(CONTROL) >> 6) & 3;
        if wc == 0 {
            return;
        }
        let (mut sx, mut sy) = *dst;
        let mut ex = sx + *dx - 1;
        let mut ey = sy + *dy - 1;
        let (ws, we) = (self.b[5], self.b[6]);
        self.put(crate::ctx::ST_V, wc == 1);
        let mut adj = 0u32;
        if x(ws) > sx {
            adj = adj.wrapping_add(((x(ws) - sx) as u32).wrapping_mul(srcbpp));
            sx = x(ws);
            self.put(crate::ctx::ST_V, true);
        }
        if ex > x(we) {
            ex = x(we);
            self.put(crate::ctx::ST_V, true);
        }
        if y(ws) > sy {
            let convsp = 1u32 << (!self.rw(CONVSP) & 0x1f);
            adj = adj.wrapping_add(((y(ws) - sy) as u32).wrapping_mul(convsp));
            sy = y(ws);
            self.put(crate::ctx::ST_V, true);
        }
        if ey > y(we) {
            ey = y(we);
            self.put(crate::ctx::ST_V, true);
        }
        *saddr = saddr.wrapping_add(adj);
        *dst = (sx, sy);
        *dx = ex - sx + 1;
        *dy = ey - sy + 1;
    }

    /// Pixels in the partial word on the left, on the right, and whole words
    /// between (MAME's FILL / PIXBLT split).
    fn partials(daddr: u32, dx: i32, bpp: u32) -> (i32, i32, i32) {
        let ppw = (16 / bpp) as i32;
        let mut left = (ppw - ((daddr & 15) / bpp) as i32) & (ppw - 1);
        let mut right = ((daddr.wrapping_add((dx as u32).wrapping_mul(bpp)) & 15) / bpp) as i32;
        let mut full = dx - left - right;
        if full < 0 {
            left = dx;
            right = 0;
            full = 0;
        } else {
            full /= ppw;
        }
        (left, right, full)
    }

    /// FILL XY / PIXBLT B,XY (PIXBLT when `src` is the 1-bit source address):
    /// DYDX (B7) pixels at DADDR (B2), a word at a time as the CPU does them
    /// (each destination word read once, its pixels set, written back), then
    /// SADDR (B0) and DADDR (B2) advanced past the rows.
    fn blit(&mut self, pixblt: bool) {
        let ps = self.psize();
        let ctl = self.rw(CONTROL);
        let (trans, rop) = (ctl & 0x20 != 0, (ctl >> 10) & 0x1f);
        let dydx = self.b[7];
        let (mut dx, mut dy) = (x(dydx), y(dydx));
        let mut saddr = self.b[0];
        let d = self.b[2];
        let mut dst = (x(d), y(d));
        self.clip(1, &mut saddr, &mut dst, &mut dx, &mut dy);
        let mut daddr = self.dxytol(xy(dst.0, dst.1)) & !(ps - 1);
        if dx <= 0 || dy <= 0 || (ctl >> 6) & 3 == 1 {
            return;
        }
        let (left, right, full) = Self::partials(daddr, dx, ps);
        let ppw = 16 / ps;
        let pmask = mask(ps);
        let (c0, c1) = (self.b[8], self.b[9]);
        let pixel = |word: &mut u16, m: u16, colour: u32| {
            let p = (colour as u16) & m;
            if !trans || p != 0 {
                *word = (*word & !m) | p;
            }
        };
        for _ in 0..dy {
            let mut sw = saddr >> 4;
            let mut dw = daddr >> 4;
            let mut src = 0u16;
            let mut smask: u16 = 0;
            if pixblt {
                src = self.mem.rd(sw << 4);
                sw = sw.wrapping_add(1);
                smask = 1 << (saddr & 15);
            }
            let mut run = |c: &mut Ctx, word: &mut u16, mut m: u16, n: i32| {
                for _ in 0..n {
                    let colour = if !pixblt || src & smask != 0 { c1 } else { c0 };
                    pixel(word, m, colour);
                    if pixblt {
                        smask <<= 1;
                        if smask == 0 {
                            src = c.mem.rd(sw << 4);
                            sw = sw.wrapping_add(1);
                            smask = 1;
                        }
                    }
                    m = ((m as u32) << ps) as u16;
                }
            };
            if left != 0 {
                let mut w = self.mem.rd(dw << 4);
                run(self, &mut w, (pmask << (daddr & 15)) as u16, left);
                self.mem.wr(dw << 4, w);
                dw = dw.wrapping_add(1);
            }
            for _ in 0..full {
                let mut w = if rop != 0 || trans { self.mem.rd(dw << 4) } else { 0 };
                run(self, &mut w, pmask as u16, ppw as i32);
                self.mem.wr(dw << 4, w);
                dw = dw.wrapping_add(1);
            }
            if right != 0 {
                let mut w = self.mem.rd(dw << 4);
                run(self, &mut w, pmask as u16, right);
                self.mem.wr(dw << 4, w);
            }
            saddr = saddr.wrapping_add(self.b[1]);
            daddr = daddr.wrapping_add(self.b[3]);
        }
        let rows = y(dydx);
        if pixblt {
            self.b[0] = self.b[0].wrapping_add((rows as u32).wrapping_mul(self.b[1]));
        }
        self.b[2] = xy(x(d), y(d) + rows);
    }

    /// FILL XY: DYDX (B7) pixels of COLOR1 (B9) from DADDR (B2).
    pub fn fill_xy(&mut self) {
        self.blit(false);
    }

    /// PIXBLT B,XY: a 1-bit source (SADDR B0, pitch SPTCH B1) expanded
    /// into COLOR1 (B9) for 1 bits and COLOR0 (B8) for 0 bits, DYDX (B7)
    /// pixels to DADDR (B2).
    pub fn pixblt_b_xy(&mut self) {
        self.blit(true);
    }
}

fn mask(ps: u32) -> u32 {
    if ps >= 32 {
        !0
    } else {
        (1 << ps) - 1
    }
}
