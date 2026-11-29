#![allow(dead_code)]
use crate::theme::pal;
use eframe::egui::{vec2, Color32, Painter, Rect, Shape, Stroke};

pub const OPEN: &str = "\u{E000}";
pub const UNDO: &str = "\u{E001}";
pub const REDO: &str = "\u{E002}";
pub const DEL: &str = "\u{E003}";
pub const DUP: &str = "\u{E004}";
pub const EXPORT: &str = "\u{E005}";
pub const ERASER: &str = "\u{E006}";
pub const CURSOR: &str = "\u{E007}";
pub const THEME: &str = "\u{E008}";
pub const INFO: &str = "\u{E009}";
pub const HELP: &str = "\u{E00A}";
pub const EYE: &str = "\u{E00B}";
pub const LOCK: &str = "\u{E00C}";
pub const FH: &str = "\u{E00D}";
pub const FV: &str = "\u{E00E}";
pub const FIT: &str = "\u{E00F}";
pub const PACK: &str = "\u{E010}";
pub const SNAP: &str = "\u{E011}";
pub const TEX: &str = "\u{E012}";
pub const SELC: &str = "\u{E013}";
pub const MOVE: &str = "\u{E014}";
pub const ADJ: &str = "\u{E015}";
pub const FRAME: &str = "\u{E016}";
pub const ZOOM: &str = "\u{E017}";
pub const IMG: &str = "\u{E018}";

pub fn logo(pt: &Painter, r: Rect) {
    let p = pal();
    let u = r.width() / 16.;
    let q = |x: f32, y: f32| r.min + vec2(x * u, y * u);
    pt.rect_filled(r, 0., Color32::from_rgb(24, 26, 30));
    pt.rect_stroke(r, 0., Stroke::new((u * 0.5).max(1.), p.ac));
    let (tl, tr, br, bl) = ([2., 1.5f32], [14., 3.5f32], [14., 12.5f32], [2., 14.5f32]);
    let bi = |a: f32, b: f32| {
        let t = [tl[0] + (tr[0] - tl[0]) * a, tl[1] + (tr[1] - tl[1]) * a];
        let d = [bl[0] + (br[0] - bl[0]) * a, bl[1] + (br[1] - bl[1]) * a];
        q(t[0] + (d[0] - t[0]) * b, t[1] + (d[1] - t[1]) * b)
    };
    for i in 0..4 {
        for j in 0..4 {
            let col = if (i + j) % 2 == 0 { p.ac } else { p.ac.gamma_multiply(0.45) };
            let (a0, a1, b0, b1) = (i as f32 / 4., (i + 1) as f32 / 4., j as f32 / 4., (j + 1) as f32 / 4.);
            pt.add(Shape::convex_polygon(vec![bi(a0, b0), bi(a1, b0), bi(a1, b1), bi(a0, b1)], col, Stroke::NONE));
        }
    }
    for c in [bi(0., 0.), bi(1., 0.), bi(1., 1.), bi(0., 1.)] {
        let h = Rect::from_center_size(c, vec2(u * 1.8, u * 1.8));
        pt.rect_filled(h, 0., Color32::from_gray(245));
        pt.rect_stroke(h, 0., Stroke::new((u * 0.35).max(1.), Color32::from_gray(20)));
    }
}
