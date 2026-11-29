use crate::geom::P;
use crate::model::*;
use crate::theme::*;
use crate::{adj, comp};
use eframe::egui::{self, Align, Align2, Color32, ColorImage, Context, FontId, Frame, Id, Key, LayerId, Layout, Margin, Order, RichText, Stroke, TextureHandle, TextureOptions};
use image::{imageops, RgbaImage};
use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub struct App {
    pub srcs: Vec<Src>,
    pub si: usize,
    pub tool: Tool,
    pub cur: Option<Sel>,
    pub edit: Option<u64>,
    pub dpt: Option<usize>,
    pub anc: P,
    pub mk: bool,
    pub lock: bool,
    pub ll: bool,
    pub prev: Option<TextureHandle>,
    pub pd: bool,
    pub vws: HashMap<u64, Vw>,
    pub stex: HashMap<u64, TextureHandle>,
    pub ltx: HashMap<u64, (u64, TextureHandle)>,
    pub cv: Vw,
    pub cw: u32,
    pub ch: u32,
    pub bg: bool,
    pub bgc: Color32,
    pub layers: Vec<Layer>,
    pub ls: Option<usize>,
    pub find: String,
    pub nid: u64,
    pub tn: u32,
    pub msg: String,
    pub th: u8,
    pub wel: bool,
    pub wsh: bool,
    pub ct: CTool,
    pub er_r: f32,
    pub lp: Option<P>,
    pub circ: bool,
    pub fmt: Fmt,
    pub ex: u32,
    pub ey: u32,
    pub rs: bool,
    pub auto: bool,
    pub snap: bool,
    pub thr: f32,
    pub gd: Vec<(bool, f32)>,
    pub sout: bool,
    pub sfill: bool,
    pub sgrid: bool,
    pub dr: Option<Drag>,
    pub md: Option<Drag>,
    pub undo: Vec<Snap>,
    pub redo: Vec<Snap>,
    pub req: u8,
    pub hot: bool,
    pub pdn: bool,
    pub rm: Option<u64>,
    pub help: bool,
    pub about: bool,
    pub kb: (String, String, f64),
}

pub fn ctex(ctx: &Context, name: &str, img: &RgbaImage) -> TextureHandle {
    let (w, h) = img.dimensions();
    let m = w.max(h);
    let small;
    let r = if m > 4096 {
        let k = 4096. / m as f32;
        small = imageops::resize(img, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1), imageops::FilterType::Triangle);
        &small
    } else {
        img
    };
    let ci = ColorImage::from_rgba_unmultiplied([r.width() as usize, r.height() as usize], r.as_raw());
    ctx.load_texture(name, ci, TextureOptions::LINEAR)
}

fn lkey(l: &Layer) -> u64 {
    let mut h = DefaultHasher::new();
    (Arc::as_ptr(&l.base) as usize).hash(&mut h);
    for f in [l.adj.br, l.adj.ct] {
        f.to_bits().hash(&mut h);
    }
    (l.adj.inv, l.adj.bw, l.adj.px).hash(&mut h);
    l.ev.hash(&mut h);
    if l.adj.px {
        l.adj.pz.hash(&mut h);
    }
    h.finish()
}

fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (th, wsh) = load_cfg();
        set_th(th);
        fonts(&cc.egui_ctx);
        visuals(&cc.egui_ctx);
        App {
            srcs: vec![],
            si: 0,
            tool: Tool::Quad,
            cur: None,
            edit: None,
            dpt: None,
            anc: [0.; 2],
            mk: false,
            lock: true,
            ll: false,
            prev: None,
            pd: false,
            vws: HashMap::new(),
            stex: HashMap::new(),
            ltx: HashMap::new(),
            cv: Vw::new(),
            cw: 1024,
            ch: 1024,
            bg: false,
            bgc: Color32::from_rgb(40, 40, 40),
            layers: vec![],
            ls: None,
            find: String::new(),
            nid: 0,
            tn: 0,
            msg: "Ready".into(),
            th,
            wel: wsh,
            wsh,
            ct: CTool::Select,
            er_r: 24.,
            lp: None,
            circ: false,
            fmt: Fmt::Png,
            ex: 1024,
            ey: 1024,
            rs: false,
            auto: true,
            snap: true,
            thr: 8.,
            gd: vec![],
            sout: true,
            sfill: true,
            sgrid: false,
            dr: None,
            md: None,
            undo: vec![],
            redo: vec![],
            req: 0,
            hot: false,
            pdn: false,
            rm: None,
            help: false,
            about: false,
            kb: (String::new(), String::new(), -100.),
        }
    }

    pub fn set_theme(&mut self, ctx: &Context, i: u8) {
        self.th = i;
        set_th(i);
        visuals(ctx);
        save_cfg(i, self.wsh);
    }

    pub fn note(&mut self, ctx: &Context, k: &str, a: &str) {
        self.kb = (k.to_string(), a.to_string(), ctx.input(|i| i.time));
    }

    pub fn open(&mut self) {
        let Some(fs) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "bmp", "webp", "tif", "tiff"]).pick_files() else {
            return;
        };
        self.load(fs);
    }

    pub fn load(&mut self, fs: Vec<PathBuf>) {
        let (mut ok, mut bad) = (0, 0);
        for p in fs {
            match image::open(&p) {
                Ok(i) => {
                    self.nid += 1;
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    self.srcs.push(Src { id: self.nid, name, path: p, img: Arc::new(i.to_rgba8()), sels: vec![] });
                    self.si = self.srcs.len() - 1;
                    self.cancel();
                    ok += 1;
                }
                Err(_) => bad += 1,
            }
        }
        self.msg = if bad > 0 { format!("Loaded {ok} image(s), {bad} failed") } else { format!("Loaded {ok} image(s)") };
    }

    fn drops(&mut self, ctx: &Context) {
        let fs: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !fs.is_empty() {
            self.load(fs);
        }
    }

    pub fn ask_rm(&mut self, id: u64) {
        if self.layers.iter().any(|l| l.src == id) {
            self.rm = Some(id);
        } else {
            self.rmsrc(id);
        }
    }

    pub fn rmsrc(&mut self, id: u64) {
        let old = self.si;
        let cid = self.srcs.get(self.si).map(|s| s.id);
        let sl = self.ls.and_then(|i| self.layers.get(i)).map(|l| l.id);
        self.layers.retain(|l| l.src != id);
        self.srcs.retain(|s| s.id != id);
        self.ls = sl.and_then(|d| self.layers.iter().position(|l| l.id == d));
        self.si = match cid.and_then(|d| self.srcs.iter().position(|s| s.id == d)) {
            Some(p) => p,
            None => old.min(self.srcs.len().saturating_sub(1)),
        };
        if cid == Some(id) {
            self.cancel();
        }
        self.vws.remove(&id);
        self.stex.remove(&id);
    }

    pub fn newsel(&mut self, k: Kind) -> Sel {
        self.tn += 1;
        Sel { id: 0, name: format!("Tex {:02}", self.tn), kind: k, pts: vec![], col: PAL[self.tn as usize % PAL.len()], w: 256, h: 256, auto: true }
    }

    pub fn cancel(&mut self) {
        self.cur = None;
        self.edit = None;
        self.dpt = None;
        self.mk = false;
        self.prev = None;
        self.pd = false;
    }

    pub fn store(&mut self) -> Option<(usize, u64, bool)> {
        let mut c = self.cur.take()?;
        if !c.ok() {
            self.msg = "Selection incomplete".into();
            self.cur = Some(c);
            return None;
        }
        let ed = self.edit.take();
        let id = match ed {
            Some(d) => d,
            None => {
                self.nid += 1;
                self.nid
            }
        };
        c.id = id;
        let si = self.si;
        if let Some(x) = self.srcs[si].sels.iter_mut().find(|x| x.id == id) {
            *x = c;
        } else {
            self.srcs[si].sels.push(c);
        }
        self.prev = None;
        self.pd = false;
        Some((si, id, ed.is_some()))
    }

    pub fn commit(&mut self) -> Option<(usize, u64)> {
        let (si, id, ed) = self.store()?;
        if ed {
            self.refresh(si, id);
            self.msg = "Selection updated".into();
        } else if self.auto {
            self.add_layer(si, id);
        } else {
            self.msg = "Selection confirmed".into();
        }
        Some((si, id))
    }

    fn extract(&self, si: usize, sid: u64) -> Option<RgbaImage> {
        let s = self.srcs.get(si)?;
        let x = s.sels.iter().find(|x| x.id == sid)?;
        x.run(&s.img, x.w, x.h)
    }

    fn uname(&self, b: &str) -> String {
        let mut n = b.to_string();
        let mut k = 1;
        while self.layers.iter().any(|l| l.name == n) {
            k += 1;
            n = format!("{b} {k}");
        }
        n
    }

    pub fn add_layer(&mut self, si: usize, sid: u64) {
        let Some(im) = self.extract(si, sid) else {
            self.msg = "Extraction failed: check the selection".into();
            return;
        };
        let nm = self.srcs[si].sels.iter().find(|x| x.id == sid).map(|x| x.name.clone()).unwrap_or_default();
        let name = self.uname(&nm);
        let (w, h) = (im.width() as f32, im.height() as f32);
        let k = (self.cw as f32 / w).min(self.ch as f32 / h).min(1.);
        let off = (self.layers.len() % 8) as f32 * 16.;
        let (cx, cy) = (self.cw as f32 / 2. + off, self.ch as f32 / 2. + off);
        self.nid += 1;
        self.layers.push(Layer {
            id: self.nid,
            name: name.clone(),
            base: Arc::new(im),
            cx,
            cy,
            w: w * k,
            h: h * k,
            rot: 0.,
            fx: false,
            fy: false,
            vis: true,
            lock: false,
            src: self.srcs[si].id,
            sel: sid,
            adj: Adj::new(),
            home: [cx, cy, w * k, h * k],
            er: None,
            ev: 0,
        });
        self.ls = Some(self.layers.len() - 1);
        self.msg = format!("Extracted {name} ({}x{}) and added to canvas", w as u32, h as u32);
    }

    pub fn upd(&mut self, i: usize, si: usize, sid: u64) {
        let Some(im) = self.extract(si, sid) else {
            self.msg = "Extraction failed: check the selection".into();
            return;
        };
        let sr = self.srcs[si].id;
        let l = &mut self.layers[i];
        l.base = Arc::new(im);
        l.er = None;
        l.src = sr;
        l.sel = sid;
        self.msg = "Texture updated".into();
    }

    fn refresh(&mut self, si: usize, sid: u64) {
        let ids: Vec<usize> = self.layers.iter().enumerate().filter(|(_, l)| l.sel == sid).map(|(i, _)| i).collect();
        for i in ids {
            self.upd(i, si, sid);
        }
    }

    pub fn mkprev(&mut self, ctx: &Context) {
        self.pd = false;
        let Some(c) = &self.cur else {
            self.prev = None;
            return;
        };
        if !c.ok() || self.si >= self.srcs.len() {
            self.prev = None;
            return;
        }
        let k = (240. / c.w.max(c.h) as f32).min(1.);
        let (w, h) = (((c.w as f32 * k) as u32).max(1), ((c.h as f32 * k) as u32).max(1));
        self.prev = c.run(&self.srcs[self.si].img, w, h).map(|i| ctex(ctx, "prev", &i));
    }

    pub fn ensure(&mut self, ctx: &Context) {
        for l in &self.layers {
            let k = lkey(l);
            if self.ltx.get(&l.id).map_or(true, |e| e.0 != k) {
                let im = adj::eff(l);
                let t = ctex(ctx, &format!("l{}", l.id), &im);
                self.ltx.insert(l.id, (k, t));
            }
        }
        if self.ltx.len() > self.layers.len() + 16 {
            let ids: Vec<u64> = self.layers.iter().map(|l| l.id).collect();
            self.ltx.retain(|k, _| ids.contains(k));
        }
    }

    pub fn pack(&mut self) {
        let cw = self.cw as f32;
        let (mut x, mut y, mut rh) = (0f32, 0f32, 0f32);
        for l in &mut self.layers {
            l.rot = 0.;
            if x + l.w > cw && x > 0. {
                x = 0.;
                y += rh;
                rh = 0.;
            }
            l.cx = x + l.w / 2.;
            l.cy = y + l.h / 2.;
            x += l.w;
            rh = rh.max(l.h);
        }
        self.msg = "Layers packed".into();
    }

    pub fn dup(&mut self) {
        if let Some(i) = self.ls.filter(|&i| i < self.layers.len()) {
            let mut l = self.layers[i].clone();
            self.nid += 1;
            l.id = self.nid;
            l.name = self.uname(&format!("{} copy", l.name));
            l.cx += 16.;
            l.cy += 16.;
            self.layers.push(l);
            self.ls = Some(self.layers.len() - 1);
        }
    }

    pub fn del(&mut self) {
        if let Some(i) = self.ls.filter(|&i| i < self.layers.len()) {
            self.layers.remove(i);
            self.ls = None;
        }
    }

    pub fn reset_tf(&mut self) {
        if let Some(i) = self.ls.filter(|&i| i < self.layers.len()) {
            let l = &mut self.layers[i];
            l.cx = l.home[0];
            l.cy = l.home[1];
            l.w = l.home[2];
            l.h = l.home[3];
            l.rot = 0.;
            l.fx = false;
            l.fy = false;
            self.msg = "Transform reset to the state when first added".into();
        }
    }

    pub fn reset_adj(&mut self) {
        if let Some(i) = self.ls.filter(|&i| i < self.layers.len()) {
            self.layers[i].adj = Adj::new();
            self.msg = "Adjustments reset".into();
        }
    }

    fn enc(&self, im: &RgbaImage, p: &Path) -> Result<(), String> {
        let r = if self.fmt == Fmt::Jpg { image::DynamicImage::ImageRgba8(im.clone()).to_rgb8().save(p) } else { im.save(p) };
        r.map_err(|e| e.to_string())
    }

    fn size(&self, im: RgbaImage) -> RgbaImage {
        if self.rs && (im.width() != self.ex || im.height() != self.ey) {
            imageops::resize(&im, self.ex.max(1), self.ey.max(1), imageops::FilterType::Lanczos3)
        } else {
            im
        }
    }

    fn render_all(&self) -> RgbaImage {
        let ls: Vec<&Layer> = self.layers.iter().filter(|l| l.vis).collect();
        let ims: Vec<Cow<RgbaImage>> = ls.iter().map(|l| adj::eff(l)).collect();
        let it: Vec<(&Layer, &RgbaImage)> = ls.iter().zip(ims.iter()).map(|(l, c)| (*l, &**c)).collect();
        let bg = if self.bg { Some(self.bgc.to_array()) } else { None };
        comp::render(self.cw, self.ch, bg, &it)
    }

    fn lay_img(&self, l: &Layer) -> RgbaImage {
        let e = adj::eff(l);
        let (w, h) = e.dimensions();
        let mut t = l.clone();
        t.w = w as f32;
        t.h = h as f32;
        t.cx = t.w / 2.;
        t.cy = t.h / 2.;
        t.rot = 0.;
        self.size(comp::render(w, h, None, &[(&t, &*e)]))
    }

    pub fn exp_canvas(&mut self) {
        let e = self.fmt.ext();
        let Some(p) = rfd::FileDialog::new().set_file_name(format!("texture_sheet.{e}")).add_filter(e, &[e]).save_file() else {
            return;
        };
        let im = self.size(self.render_all());
        self.msg = match self.enc(&im, &p) {
            Ok(_) => format!("Exported {}", p.display()),
            Err(e) => format!("Export failed: {e}"),
        };
    }

    pub fn exp_layer(&mut self) {
        let Some(l) = self.ls.and_then(|i| self.layers.get(i)) else {
            self.msg = "No layer selected".into();
            return;
        };
        let e = self.fmt.ext();
        let Some(p) = rfd::FileDialog::new().set_file_name(format!("{}.{e}", clean(&l.name))).add_filter(e, &[e]).save_file() else {
            return;
        };
        let im = self.lay_img(l);
        self.msg = match self.enc(&im, &p) {
            Ok(_) => format!("Exported {}", p.display()),
            Err(e) => format!("Export failed: {e}"),
        };
    }

    pub fn exp_all(&mut self) {
        let Some(d) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        let (mut ok, mut bad) = (0, 0);
        for (i, l) in self.layers.iter().enumerate().filter(|(_, l)| l.vis) {
            let p = d.join(format!("{:02}_{}.{}", i, clean(&l.name), self.fmt.ext()));
            match self.enc(&self.lay_img(l), &p) {
                Ok(_) => ok += 1,
                Err(_) => bad += 1,
            }
        }
        self.msg = format!("Exported {ok} layers, {bad} failed");
    }

    fn sig(&self) -> u64 {
        let mut h = DefaultHasher::new();
        (self.cw, self.ch, self.bg).hash(&mut h);
        self.bgc.to_array().hash(&mut h);
        for s in &self.srcs {
            (s.id, &s.name, Arc::as_ptr(&s.img) as usize).hash(&mut h);
            for x in &s.sels {
                (x.id, &x.name, x.w, x.h, x.kind == Kind::Quad, x.kind == Kind::Free, x.kind == Kind::Ell).hash(&mut h);
                for p in &x.pts {
                    p[0].to_bits().hash(&mut h);
                    p[1].to_bits().hash(&mut h);
                }
            }
        }
        for l in &self.layers {
            (l.id, &l.name, Arc::as_ptr(&l.base) as usize, l.src, l.sel, l.ev).hash(&mut h);
            for f in [l.cx, l.cy, l.w, l.h, l.rot, l.adj.br, l.adj.ct] {
                f.to_bits().hash(&mut h);
            }
            (l.fx, l.fy, l.vis, l.lock, l.adj.inv, l.adj.bw, l.adj.px, l.adj.pz).hash(&mut h);
        }
        h.finish()
    }

    fn snap_now(&self) -> Snap {
        Snap { srcs: self.srcs.clone(), layers: self.layers.clone(), cw: self.cw, ch: self.ch, bg: self.bg, bgc: self.bgc, si: self.si, ls: self.ls }
    }

    fn put(&mut self, s: Snap) {
        if (self.cw, self.ch) != (s.cw, s.ch) {
            self.cv.z = 0.;
        }
        self.srcs = s.srcs;
        self.layers = s.layers;
        self.cw = s.cw;
        self.ch = s.ch;
        self.bg = s.bg;
        self.bgc = s.bgc;
        self.si = s.si.min(self.srcs.len().saturating_sub(1));
        self.ls = s.ls.filter(|&i| i < self.layers.len());
        self.cancel();
        self.md = None;
        self.dr = None;
        self.lp = None;
        self.hot = false;
        self.stex.retain(|k, _| self.srcs.iter().any(|s| s.id == *k));
        self.vws.retain(|k, _| self.srcs.iter().any(|s| s.id == *k));
    }

    pub fn hist(&mut self, ctx: &Context, redo: bool, k: &str) {
        let nm = if redo { "Redo" } else { "Undo" };
        let s = if redo { self.redo.pop() } else { self.undo.pop() };
        let Some(s) = s else {
            self.msg = format!("Nothing to {}", nm.to_lowercase());
            return;
        };
        let cur = self.snap_now();
        if redo {
            self.undo.push(cur);
        } else {
            self.redo.push(cur);
        }
        self.put(s);
        self.note(ctx, k, nm);
        self.msg = format!("{nm} done");
    }

    fn hk(&mut self, ctx: &Context) {
        if ctx.wants_keyboard_input() || self.wel {
            return;
        }
        let (c, s, z, y) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift, i.key_pressed(Key::Z), i.key_pressed(Key::Y)));
        if c && z && !s {
            self.hist(ctx, false, "Ctrl + Z");
        } else if c && y {
            self.hist(ctx, true, "Ctrl + Y");
        } else if c && z && s {
            self.hist(ctx, true, "Ctrl + Shift + Z");
        }
    }

    fn keys(&mut self, ctx: &Context) {
        if ctx.wants_keyboard_input() || self.rm.is_some() || self.wel {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::F1)) {
            self.help = !self.help;
            self.note(ctx, "F1", "Help and shortcuts");
        }
        let (cm, en, es, dl, x) = ctx.input(|i| (i.modifiers.command, i.key_pressed(Key::Enter), i.key_pressed(Key::Escape), i.key_pressed(Key::Delete), i.key_pressed(Key::X)));
        if en && self.md.is_none() && self.cur.is_some() && self.commit().is_some() {
            self.note(ctx, "Enter", "Confirm selection");
        }
        if es && self.md.is_none() && self.dr.is_none() && self.cur.is_some() {
            self.cancel();
            self.note(ctx, "Esc", "Cancel selection");
        }
        if (dl || x) && !cm && self.md.is_none() && self.ls.map_or(false, |i| i < self.layers.len()) {
            self.del();
            self.note(ctx, if x { "X" } else { "Del" }, "Delete texture");
        }
    }

    pub fn kbd(&self, ctx: &Context) -> bool {
        !ctx.wants_keyboard_input() && !self.wel && self.rm.is_none()
    }

    fn kbar(&self, ui: &mut egui::Ui, ctx: &Context) -> bool {
        let t = ctx.input(|i| i.time) - self.kb.2;
        if t < 2.5 && !self.kb.0.is_empty() {
            let a = (1. - (t as f32 - 1.5).max(0.)).clamp(0., 1.);
            let pl = pal();
            Frame::none().stroke(Stroke::new(1.0f32, pl.ac.gamma_multiply(a))).inner_margin(Margin::symmetric(6., 1.)).show(ui, |ui| {
                ui.label(RichText::new(&self.kb.0).color(pl.ac.gamma_multiply(a)));
            });
            ui.label(RichText::new(&self.kb.1).color(pl.tx.gamma_multiply(a)));
            ctx.request_repaint_after(Duration::from_millis(50));
            return true;
        }
        false
    }

    fn rm_ui(&mut self, ctx: &Context) {
        let Some(id) = self.rm else {
            return;
        };
        let n = self.layers.iter().filter(|l| l.src == id).count();
        let nm = self.srcs.iter().find(|s| s.id == id).map(|s| s.name.clone()).unwrap_or_default();
        let mut act = 0u8;
        egui::Window::new("Remove image").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0., 0.]).show(ctx, |ui| {
            ui.label(format!("Remove {nm} and its {n} texture(s) on the canvas?"));
            ui.label("You can undo this with Ctrl+Z.");
            ui.horizontal(|ui| {
                if ui.button("Remove").clicked() {
                    act = 1;
                }
                if ui.button("Cancel").clicked() {
                    act = 2;
                }
            });
        });
        if act == 1 {
            self.rmsrc(id);
            self.rm = None;
            self.msg = "Image removed".into();
        } else if act == 2 {
            self.rm = None;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.hk(ctx);
        if self.req != 0 {
            let r = self.req;
            self.req = 0;
            self.hist(ctx, r == 2, "Menu");
        }
        let fr = self.snap_now();
        let h0 = self.sig();
        self.drops(ctx);
        if self.pd {
            self.mkprev(ctx);
        }
        self.keys(ctx);
        self.ensure(ctx);
        self.menu(ctx);
        let src = self.srcs.get(self.si).map(|s| format!("image {}x{} @ {:.0}%", s.img.width(), s.img.height(), self.vws.get(&s.id).map_or(0., |v| v.z) * 100.)).unwrap_or_default();
        let info = format!("{src} | canvas {}x{} @ {:.0}% | {}", self.cw, self.ch, self.cv.z * 100., self.tool.name());
        egui::TopBottomPanel::bottom("st").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.msg);
                if !self.kbar(ui, ctx) && ui.available_width() > 760. {
                    ui.label(RichText::new("G Move  R Rotate  S Scale  E Eraser  X Delete  F1 Help").color(pal().tx.gamma_multiply(0.6)));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(info);
                });
            });
        });
        egui::SidePanel::right("rp").default_width(330.).show(ctx, |ui| self.side(ui, ctx));
        egui::SidePanel::left("lp").resizable(true).default_width(ctx.screen_rect().width() * 0.38).width_range(300.0..=2400.0).show(ctx, |ui| self.src_ui(ui, ctx));
        egui::CentralPanel::default().show(ctx, |ui| self.canvas_ui(ui, ctx));
        self.help_ui(ctx);
        self.rm_ui(ctx);
        self.welcome(ctx);
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("drop")));
            let r = ctx.screen_rect();
            p.rect_filled(r, 0., Color32::from_rgba_unmultiplied(4, 12, 6, 200));
            p.text(r.center(), Align2::CENTER_CENTER, "Drop images to import", FontId::proportional(24.), pal().ac);
        }
        let dn = ctx.input(|i| i.pointer.any_down());
        let h1 = self.sig();
        if h1 != h0 {
            if !self.hot {
                self.undo.push(fr);
                self.redo.clear();
                if self.undo.len() > 100 {
                    self.undo.remove(0);
                }
            }
            self.hot = dn || self.pdn;
            ctx.request_repaint();
        } else if !(dn || self.pdn) {
            self.hot = false;
        }
        self.pdn = dn;
    }
}
