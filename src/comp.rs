use crate::extract::samp;
use crate::model::Layer;
use image::{Rgba, RgbaImage};

fn over(d: &mut Rgba<u8>, s: [f32; 4]) {
    let sa = s[3] / 255.;
    let da = d[3] as f32 / 255.;
    let oa = sa + da * (1. - sa);
    if oa <= 0. {
        return;
    }
    for k in 0..3 {
        d[k] = ((s[k] * sa + d[k] as f32 * da * (1. - sa)) / oa).clamp(0., 255.) as u8;
    }
    d[3] = (oa * 255.).clamp(0., 255.) as u8;
}

pub fn render(cw: u32, ch: u32, bg: Option<[u8; 4]>, ls: &[(&Layer, &RgbaImage)]) -> RgbaImage {
    let mut o = RgbaImage::from_pixel(cw, ch, Rgba(bg.unwrap_or([0, 0, 0, 0])));
    for (l, im) in ls {
        let (s, c) = l.rot.to_radians().sin_cos();
        let (hw, hh) = (l.w / 2., l.h / 2.);
        let ex = hw * c.abs() + hh * s.abs();
        let ey = hw * s.abs() + hh * c.abs();
        let x0 = (l.cx - ex).floor().max(0.) as i32;
        let x1 = (l.cx + ex).ceil().min(cw as f32) as i32;
        let y0 = (l.cy - ey).floor().max(0.) as i32;
        let y1 = (l.cy + ey).ceil().min(ch as f32) as i32;
        let (iw, ih) = (im.width() as f32, im.height() as f32);
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = (x as f32 + 0.5 - l.cx, y as f32 + 0.5 - l.cy);
                let (lx, ly) = (dx * c + dy * s, -dx * s + dy * c);
                if lx.abs() > hw || ly.abs() > hh {
                    continue;
                }
                let mut u = lx / l.w + 0.5;
                let mut v = ly / l.h + 0.5;
                if l.fx {
                    u = 1. - u;
                }
                if l.fy {
                    v = 1. - v;
                }
                let sp = samp(im, u * iw - 0.5, v * ih - 0.5);
                over(o.get_pixel_mut(x as u32, y as u32), sp);
            }
        }
    }
    o
}
