use crate::model::{Adj, Layer};
use image::{Rgba, RgbaImage};
use rayon::prelude::*;
use std::borrow::Cow;

fn pix(i: &RgbaImage, z: u32) -> RgbaImage {
    let (w, h) = i.dimensions();
    let mut o = RgbaImage::new(w, h);
    let mut y = 0;
    while y < h {
        let y1 = (y + z).min(h);
        let mut x = 0;
        while x < w {
            let x1 = (x + z).min(w);
            let mut s = [0u32; 4];
            for yy in y..y1 {
                for xx in x..x1 {
                    let p = i.get_pixel(xx, yy).0;
                    for k in 0..4 {
                        s[k] += p[k] as u32;
                    }
                }
            }
            let n = (x1 - x) * (y1 - y);
            let c = Rgba([(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8, (s[3] / n) as u8]);
            for yy in y..y1 {
                for xx in x..x1 {
                    o.put_pixel(xx, yy, c);
                }
            }
            x = x1;
        }
        y = y1;
    }
    o
}

pub fn apply(i: &RgbaImage, a: &Adj) -> RgbaImage {
    let mut o = if a.px && a.pz > 1 { pix(i, a.pz) } else { i.clone() };
    let c = a.ct * 2.55;
    let f = (259. * (c + 255.)) / (255. * (259. - c));
    let b = a.br * 2.55;
    let (inv, bw) = (a.inv, a.bw);
    let raw: &mut [u8] = &mut o;
    raw.par_chunks_mut(4).for_each(|p| {
        let mut v = [0u8; 3];
        for k in 0..3 {
            v[k] = (f * (p[k] as f32 - 128.) + 128. + b).clamp(0., 255.) as u8;
        }
        if inv {
            for k in 0..3 {
                v[k] = 255 - v[k];
            }
        }
        if bw {
            let l = (0.299 * v[0] as f32 + 0.587 * v[1] as f32 + 0.114 * v[2] as f32) as u8;
            v = [l; 3];
        }
        p[..3].copy_from_slice(&v);
    });
    o
}

pub fn eff(l: &Layer) -> Cow<'_, RgbaImage> {
    let c = if l.adj.id() { Cow::Borrowed(&*l.base) } else { Cow::Owned(apply(&l.base, &l.adj)) };
    match &l.er {
        Some(m) if m.len() == (l.base.width() * l.base.height()) as usize => {
            let mut o = c.into_owned();
            let raw: &mut [u8] = &mut o;
            raw.par_chunks_mut(4).zip(m.par_iter()).for_each(|(p, &k)| p[3] = ((p[3] as u16 * k as u16) / 255) as u8);
            Cow::Owned(o)
        }
        _ => c,
    }
}
