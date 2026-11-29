use crate::geom::*;
use image::{Rgba, RgbaImage};
use rayon::prelude::*;

pub fn samp(i: &RgbaImage, x: f32, y: f32) -> [f32; 4] {
    let (w, h) = (i.width() as i32, i.height() as i32);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (x0, y0) = (x0 as i32, y0 as i32);
    let g = |a: i32, b: i32| i.get_pixel(a.clamp(0, w - 1) as u32, b.clamp(0, h - 1) as u32).0;
    let (p, q, r, s) = (g(x0, y0), g(x0 + 1, y0), g(x0, y0 + 1), g(x0 + 1, y0 + 1));
    let mut o = [0f32; 4];
    for k in 0..4 {
        let t = p[k] as f32 * (1. - fx) + q[k] as f32 * fx;
        let b = r[k] as f32 * (1. - fx) + s[k] as f32 * fx;
        o[k] = t * (1. - fy) + b * fy;
    }
    o
}

fn pix(i: &RgbaImage, x: f32, y: f32) -> Rgba<u8> {
    let s = samp(i, x, y);
    Rgba([(s[0] + 0.5) as u8, (s[1] + 0.5) as u8, (s[2] + 0.5) as u8, (s[3] + 0.5) as u8])
}

fn fill(w: u32, h: u32, f: impl Fn(f64, f64) -> Option<Rgba<u8>> + Sync) -> Option<RgbaImage> {
    if w == 0 || h == 0 {
        return None;
    }
    let mut b = vec![0u8; w as usize * h as usize * 4];
    b.par_chunks_mut(w as usize * 4).enumerate().for_each(|(y, r)| {
        for x in 0..w as usize {
            if let Some(p) = f(x as f64 + 0.5, y as f64 + 0.5) {
                r[x * 4..x * 4 + 4].copy_from_slice(&p.0);
            }
        }
    });
    RgbaImage::from_raw(w, h, b)
}

pub fn quad(i: &RgbaImage, q: &[P], w: u32, h: u32) -> Option<RgbaImage> {
    if q.len() != 4 {
        return None;
    }
    let d = [[0., 0.], [w as f32, 0.], [w as f32, h as f32], [0., h as f32]];
    let m = homog(&d, &[q[0], q[1], q[2], q[3]])?;
    let (iw, ih) = (i.width() as f64, i.height() as f64);
    fill(w, h, |x, y| {
        let (u, v) = apply(&m, x, y);
        if u.is_finite() && v.is_finite() && u >= 0. && v >= 0. && u < iw && v < ih {
            Some(pix(i, u as f32 - 0.5, v as f32 - 0.5))
        } else {
            None
        }
    })
}

pub fn poly(i: &RgbaImage, p: &[P], w: u32, h: u32) -> Option<RgbaImage> {
    if p.len() < 3 {
        return None;
    }
    let (x0, y0, x1, y1) = bbox(p);
    let (bw, bh) = ((x1 - x0) as f64, (y1 - y0) as f64);
    if bw < 1. || bh < 1. {
        return None;
    }
    fill(w, h, |x, y| {
        let sx = x0 as f64 + x / w as f64 * bw;
        let sy = y0 as f64 + y / h as f64 * bh;
        if inside(p, sx as f32, sy as f32) {
            Some(pix(i, sx as f32 - 0.5, sy as f32 - 0.5))
        } else {
            None
        }
    })
}

pub fn ell(i: &RgbaImage, p: &[P], w: u32, h: u32) -> Option<RgbaImage> {
    if p.len() < 4 {
        return None;
    }
    let (x0, y0, x1, y1) = bbox(p);
    let (bw, bh) = ((x1 - x0) as f64, (y1 - y0) as f64);
    if bw < 1. || bh < 1. {
        return None;
    }
    let m = w.min(h) as f64 / 2.;
    fill(w, h, |x, y| {
        let (nx, ny) = ((x / w as f64 - 0.5) * 2., (y / h as f64 - 0.5) * 2.);
        let k = ((1. - (nx * nx + ny * ny).sqrt()) * m + 0.5).clamp(0., 1.);
        if k <= 0. {
            return None;
        }
        let sx = x0 as f64 + x / w as f64 * bw;
        let sy = y0 as f64 + y / h as f64 * bh;
        let mut c = pix(i, sx as f32 - 0.5, sy as f32 - 0.5);
        c.0[3] = (c.0[3] as f64 * k) as u8;
        Some(c)
    })
}
