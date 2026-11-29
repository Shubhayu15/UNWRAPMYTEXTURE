use crate::extract;
use crate::geom::*;
use eframe::egui::{vec2, Color32, PointerButton, Pos2, Response, Ui, Vec2};
use image::RgbaImage;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Hand,
    Rect,
    Ell,
    Quad,
    Poly,
    Free,
}

impl Tool {
    pub const ALL: [Tool; 6] = [Tool::Quad, Tool::Rect, Tool::Ell, Tool::Poly, Tool::Free, Tool::Hand];

    pub fn name(self) -> &'static str {
        match self {
            Tool::Hand => "Hand",
            Tool::Rect => "Rectangle",
            Tool::Ell => "Ellipse",
            Tool::Quad => "4-Point",
            Tool::Poly => "Polygon",
            Tool::Free => "Lasso",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Tool::Hand => "Pan the view by dragging. The middle mouse button also pans in every tool.",
            Tool::Rect => "Drag out a rectangle, then fine-tune it by moving its 4 corners.",
            Tool::Ell => "Drag out a circle or oval. Hold Shift or tick Circle for a perfect circle. Drag the handles to resize and drag inside to move.",
            Tool::Quad => "Four-point perspective. Click 4 corners around a surface; it is straightened into a flat rectangle.",
            Tool::Poly => "Click to place vertices around an irregular surface. Enter closes the shape.",
            Tool::Free => "Draw around an irregular surface by dragging. Releasing the button closes the shape.",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Tool::Hand => "Drag to pan. Wheel zooms.",
            Tool::Rect => "Drag a rectangle over the surface.",
            Tool::Ell => "Drag to draw an oval. Shift makes a circle.",
            Tool::Quad => "Click 4 corners around the surface.",
            Tool::Poly => "Click to add vertices. Enter closes the shape.",
            Tool::Free => "Drag around the surface. Release to close.",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Fmt {
    Png,
    Jpg,
    Webp,
}

impl Fmt {
    pub fn ext(self) -> &'static str {
        match self {
            Fmt::Png => "png",
            Fmt::Jpg => "jpg",
            Fmt::Webp => "webp",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Quad,
    Ell,
    Poly,
    Free,
}

#[derive(Clone)]
pub struct Sel {
    pub id: u64,
    pub name: String,
    pub kind: Kind,
    pub pts: Vec<P>,
    pub col: Color32,
    pub w: u32,
    pub h: u32,
    pub auto: bool,
}

impl Sel {
    pub fn ok(&self) -> bool {
        match self.kind {
            Kind::Quad | Kind::Ell => self.pts.len() == 4,
            _ => self.pts.len() >= 3,
        }
    }

    pub fn fit(&mut self) {
        if !self.ok() {
            return;
        }
        let p = &self.pts;
        let (w, h) = if self.kind == Kind::Quad {
            ((dist(p[0], p[1]) + dist(p[3], p[2])) / 2., (dist(p[0], p[3]) + dist(p[1], p[2])) / 2.)
        } else {
            let b = bbox(p);
            (b.2 - b.0, b.3 - b.1)
        };
        self.w = (w.round() as u32).clamp(1, 16384);
        self.h = (h.round() as u32).clamp(1, 16384);
    }

    pub fn run(&self, i: &RgbaImage, w: u32, h: u32) -> Option<RgbaImage> {
        match self.kind {
            Kind::Quad => extract::quad(i, &self.pts, w, h),
            Kind::Ell => extract::ell(i, &self.pts, w, h),
            _ => extract::poly(i, &self.pts, w, h),
        }
    }

    pub fn hnd(&self) -> Vec<P> {
        if self.kind == Kind::Ell && self.pts.len() == 4 {
            ell_h(&self.pts)
        } else {
            self.pts.clone()
        }
    }

    pub fn inb(&self, x: f32, y: f32) -> bool {
        match self.kind {
            Kind::Ell => ell_in(&self.pts, x, y),
            _ => self.pts.len() > 2 && inside(&self.pts, x, y),
        }
    }

    pub fn mv(&mut self, d: [f32; 2]) {
        for p in &mut self.pts {
            p[0] += d[0];
            p[1] += d[1];
        }
    }

    pub fn drag(&mut self, i: usize, ip: P, sq: bool) {
        if self.kind != Kind::Ell || self.pts.len() != 4 {
            if i < self.pts.len() {
                self.pts[i] = ip;
            }
            return;
        }
        let (mut a, mut b) = (self.pts[0], self.pts[2]);
        if i < 4 {
            let f = self.pts[(i + 2) % 4];
            let mut m = ip;
            if sq {
                let (dx, dy) = (ip[0] - f[0], ip[1] - f[1]);
                let s = dx.abs().max(dy.abs());
                m = [f[0] + if dx < 0. { -s } else { s }, f[1] + if dy < 0. { -s } else { s }];
            }
            match i {
                0 => {
                    a = m;
                    b = f;
                }
                1 => {
                    a = [f[0], m[1]];
                    b = [m[0], f[1]];
                }
                2 => {
                    a = f;
                    b = m;
                }
                _ => {
                    a = [m[0], f[1]];
                    b = [f[0], m[1]];
                }
            }
        } else if i < 8 {
            match i {
                4 => a[1] = ip[1],
                5 => b[0] = ip[0],
                6 => b[1] = ip[1],
                _ => a[0] = ip[0],
            }
            if sq {
                if i == 4 || i == 6 {
                    let h = (b[1] - a[1]).abs();
                    let sg = if b[0] >= a[0] { 1. } else { -1. };
                    let c = (a[0] + b[0]) / 2.;
                    a[0] = c - sg * h / 2.;
                    b[0] = c + sg * h / 2.;
                } else {
                    let w = (b[0] - a[0]).abs();
                    let sg = if b[1] >= a[1] { 1. } else { -1. };
                    let c = (a[1] + b[1]) / 2.;
                    a[1] = c - sg * w / 2.;
                    b[1] = c + sg * w / 2.;
                }
            }
        }
        self.pts = vec![a, [b[0], a[1]], b, [a[0], b[1]]];
    }
}

#[derive(Clone, Copy)]
pub struct Vw {
    pub z: f32,
    pub pan: Vec2,
}

impl Vw {
    pub fn new() -> Self {
        Vw { z: 0., pan: Vec2::ZERO }
    }

    pub fn s(&self, o: Pos2, p: P) -> Pos2 {
        o + self.pan + vec2(p[0], p[1]) * self.z
    }

    pub fn i(&self, o: Pos2, s: Pos2) -> P {
        let v = (s - o - self.pan) / self.z;
        [v.x, v.y]
    }

    pub fn fit(&mut self, a: Vec2, w: f32, h: f32) {
        self.z = ((a.x / w).min(a.y / h) * 0.95).max(0.01);
        self.center(a, w, h);
    }

    pub fn center(&mut self, a: Vec2, w: f32, h: f32) {
        self.pan = (a - vec2(w, h) * self.z) / 2.;
    }

    pub fn zoom(&mut self, o: Pos2, c: Pos2, f: f32) {
        let p = self.i(o, c);
        self.z = (self.z * f).clamp(0.02, 64.);
        self.pan = c - o - vec2(p[0], p[1]) * self.z;
    }

    pub fn nav(&mut self, ui: &Ui, r: &Response, o: Pos2, hand: bool) -> u8 {
        let mut k = 0;
        if r.dragged_by(PointerButton::Middle) || (hand && r.dragged_by(PointerButton::Primary)) {
            self.pan += r.drag_delta();
            k = 1;
        }
        if r.hovered() {
            let d = ui.input(|i| i.smooth_scroll_delta.y);
            if d != 0. {
                if let Some(c) = r.hover_pos() {
                    self.zoom(o, c, (d * 0.0015).exp());
                    k = 2;
                }
            }
        }
        k
    }
}

#[derive(Clone)]
pub struct Src {
    pub id: u64,
    pub name: String,
    #[allow(dead_code)]
    pub path: PathBuf,
    pub img: Arc<RgbaImage>,
    pub sels: Vec<Sel>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Adj {
    pub br: f32,
    pub ct: f32,
    pub inv: bool,
    pub bw: bool,
    pub px: bool,
    pub pz: u32,
}

impl Adj {
    pub fn new() -> Self {
        Adj { br: 0., ct: 0., inv: false, bw: false, px: false, pz: 8 }
    }

    pub fn id(&self) -> bool {
        self.br == 0. && self.ct == 0. && !self.inv && !self.bw && !(self.px && self.pz > 1)
    }
}

#[derive(Clone)]
pub struct Layer {
    pub id: u64,
    pub name: String,
    pub base: Arc<RgbaImage>,
    pub cx: f32,
    pub cy: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
    pub fx: bool,
    pub fy: bool,
    pub vis: bool,
    pub lock: bool,
    pub src: u64,
    pub sel: u64,
    pub adj: Adj,
    pub home: [f32; 4],
    pub er: Option<Arc<Vec<u8>>>,
    pub ev: u64,
}

#[derive(Clone)]
pub struct Snap {
    pub srcs: Vec<Src>,
    pub layers: Vec<Layer>,
    pub cw: u32,
    pub ch: u32,
    pub bg: bool,
    pub bgc: Color32,
    pub si: usize,
    pub ls: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    Move,
    Rot,
    Scale,
    Size(i8, i8),
}

#[derive(Clone, Copy)]
pub struct Drag {
    pub act: Act,
    pub c: P,
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub p: P,
}

#[derive(Clone, Copy, PartialEq)]
pub enum CTool {
    Select,
    Erase,
}
