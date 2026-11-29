use crate::app::App;
use crate::geom::*;
use crate::icons as ic;
use crate::model::*;
use crate::theme::*;
use eframe::egui::{pos2, vec2, Color32, Context, CursorIcon, DragValue, Key, Mesh, Painter, PointerButton, Pos2, Rect, Sense, Shape, Stroke, TextureId, Ui};

fn rt(l: &Layer) -> (f32, f32) {
    l.rot.to_radians().sin_cos()
}

fn quadp(l: &Layer, vw: &Vw, o: Pos2) -> [Pos2; 4] {
    let (s, c) = rt(l);
    let (hw, hh) = (l.w / 2., l.h / 2.);
    [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(x, y)| vw.s(o, [l.cx + x * c - y * s, l.cy + x * s + y * c]))
}

fn hpos(l: &Layer, vw: &Vw, o: Pos2, hx: i8, hy: i8) -> Pos2 {
    let (s, c) = rt(l);
    let (x, y) = (hx as f32 * l.w / 2., hy as f32 * l.h / 2.);
    vw.s(o, [l.cx + x * c - y * s, l.cy + x * s + y * c])
}

fn rpos(l: &Layer, vw: &Vw, o: Pos2) -> Pos2 {
    let (s, c) = rt(l);
    hpos(l, vw, o, 0, -1) + vec2(s, -c) * 28.
}

fn hit_h(l: &Layer, vw: &Vw, o: Pos2, p: Pos2) -> Option<Act> {
    if rpos(l, vw, o).distance(p) <= 9. {
        return Some(Act::Rot);
    }
    for hy in -1..=1i8 {
        for hx in -1..=1i8 {
            if (hx != 0 || hy != 0) && hpos(l, vw, o, hx, hy).distance(p) <= 9. {
                return Some(Act::Size(hx, hy));
            }
        }
    }
    None
}

fn hit(l: &Layer, p: P) -> bool {
    let (s, c) = rt(l);
    let (dx, dy) = (p[0] - l.cx, p[1] - l.cy);
    let (x, y) = (dx * c + dy * s, -dx * s + dy * c);
    x.abs() <= l.w / 2. && y.abs() <= l.h / 2.
}

fn cur_icon(a: Act) -> CursorIcon {
    match a {
        Act::Size(x, 0) if x != 0 => CursorIcon::ResizeHorizontal,
        Act::Size(0, _) => CursorIcon::ResizeVertical,
        Act::Size(x, y) if x == y => CursorIcon::ResizeNwSe,
        Act::Size(_, _) => CursorIcon::ResizeNeSw,
        _ => CursorIcon::Crosshair,
    }
}

fn draw_layer(pt: &Painter, l: &Layer, t: TextureId, vw: &Vw, o: Pos2) {
    let q = quadp(l, vw, o);
    let mut uv = [pos2(0., 0.), pos2(1., 0.), pos2(1., 1.), pos2(0., 1.)];
    if l.fx {
        for u in &mut uv {
            u.x = 1. - u.x;
        }
    }
    if l.fy {
        for u in &mut uv {
            u.y = 1. - u.y;
        }
    }
    let mut m = Mesh::with_texture(t);
    for k in 0..4 {
        m.vertices.push(eframe::egui::epaint::Vertex { pos: q[k], uv: uv[k], color: Color32::WHITE });
    }
    m.indices.extend([0, 1, 2, 0, 2, 3]);
    pt.add(Shape::mesh(m));
}

fn checker(pt: &Painter, cr: Rect, clip: Rect) {
    let v = cr.intersect(clip);
    if v.width() <= 0. || v.height() <= 0. {
        return;
    }
    pt.rect_filled(v, 0., Color32::from_gray(70));
    let g = 16.;
    let mut r = ((v.min.y - cr.min.y) / g).floor() as i32;
    let mut y = cr.min.y + r as f32 * g;
    while y < v.max.y {
        let mut c = ((v.min.x - cr.min.x) / g).floor() as i32;
        let mut x = cr.min.x + c as f32 * g;
        while x < v.max.x {
            if (r + c) % 2 == 0 {
                pt.rect_filled(Rect::from_min_size(pos2(x, y), vec2(g, g)).intersect(v), 0., Color32::from_gray(95));
            }
            x += g;
            c += 1;
        }
        y += g;
        r += 1;
    }
}

fn snap1(v: [f32; 3], t: &[f32], th: f32) -> Option<(f32, f32)> {
    let mut b: Option<(f32, f32)> = None;
    for x in v {
        for &y in t {
            let d = y - x;
            if d.abs() <= th && b.map_or(true, |q| d.abs() < q.0.abs()) {
                b = Some((d, y));
            }
        }
    }
    b
}

impl App {
    fn tg(&self, sk: usize) -> (Vec<f32>, Vec<f32>) {
        let (cw, ch) = (self.cw as f32, self.ch as f32);
        let mut x = vec![0., cw / 2., cw];
        let mut y = vec![0., ch / 2., ch];
        for (j, l) in self.layers.iter().enumerate() {
            if j == sk || !l.vis {
                continue;
            }
            let (s, c) = rt(l);
            let ex = l.w / 2. * c.abs() + l.h / 2. * s.abs();
            let ey = l.w / 2. * s.abs() + l.h / 2. * c.abs();
            x.extend([l.cx - ex, l.cx, l.cx + ex]);
            y.extend([l.cy - ey, l.cy, l.cy + ey]);
        }
        (x, y)
    }

    fn restore(&mut self, d: Drag) {
        if let Some(i) = self.ls.filter(|&i| i < self.layers.len()) {
            let l = &mut self.layers[i];
            l.cx = d.c[0];
            l.cy = d.c[1];
            l.w = d.w;
            l.h = d.h;
            l.rot = d.r;
        }
    }

    fn apply(&mut self, d: Drag, p: P, sh: bool) {
        let Some(i) = self.ls.filter(|&i| i < self.layers.len()) else {
            return;
        };
        let (s, c) = d.r.to_radians().sin_cos();
        let th = self.thr / self.cv.z.max(0.01);
        let (tx, ty) = self.tg(i);
        let sn = self.snap;
        let lk = self.ll ^ sh;
        let mut g: Vec<(bool, f32)> = vec![];
        let (mut cx, mut cy, mut w, mut h, mut r) = (d.c[0], d.c[1], d.w, d.h, d.r);
        match d.act {
            Act::Move => {
                cx += p[0] - d.p[0];
                cy += p[1] - d.p[1];
                if sn {
                    let ex = d.w / 2. * c.abs() + d.h / 2. * s.abs();
                    let ey = d.w / 2. * s.abs() + d.h / 2. * c.abs();
                    if let Some((dx, t)) = snap1([cx - ex, cx, cx + ex], &tx, th) {
                        cx += dx;
                        g.push((true, t));
                    }
                    if let Some((dy, t)) = snap1([cy - ey, cy, cy + ey], &ty, th) {
                        cy += dy;
                        g.push((false, t));
                    }
                }
            }
            Act::Rot => {
                let a = (p[1] - d.c[1]).atan2(p[0] - d.c[0]) - (d.p[1] - d.c[1]).atan2(d.p[0] - d.c[0]);
                r = d.r + a.to_degrees();
                if sh {
                    r = (r / 15.).round() * 15.;
                }
                r = (r + 180.).rem_euclid(360.) - 180.;
            }
            Act::Scale => {
                let k = (dist(p, d.c) / dist(d.p, d.c).max(1.)).max(0.01);
                w = (d.w * k).max(1.);
                h = (d.h * k).max(1.);
            }
            Act::Size(hx, hy) => {
                let (fx, fy) = (hx as f32, hy as f32);
                let q = [p[0] - d.c[0], p[1] - d.c[1]];
                let (lx, ly) = (q[0] * c + q[1] * s, -q[0] * s + q[1] * c);
                let (ax, ay) = (-fx * d.w / 2., -fy * d.h / 2.);
                w = if fx != 0. { (fx * (lx - ax)).max(1.) } else { d.w };
                h = if fy != 0. { (fy * (ly - ay)).max(1.) } else { d.h };
                if lk {
                    if fx != 0. && fy != 0. {
                        let k = (w / d.w).max(h / d.h);
                        w = d.w * k;
                        h = d.h * k;
                    } else if fx != 0. {
                        h = w * d.h / d.w;
                    } else {
                        w = h * d.w / d.h;
                    }
                }
                let clx = if fx != 0. { ax + fx * w / 2. } else { 0. };
                let cly = if fy != 0. { ay + fy * h / 2. } else { 0. };
                cx = d.c[0] + clx * c - cly * s;
                cy = d.c[1] + clx * s + cly * c;
                let z = d.r.rem_euclid(360.);
                if sn && !lk && (z < 1e-3 || 360. - z < 1e-3) {
                    if fx != 0. {
                        let e = if fx > 0. { cx + w / 2. } else { cx - w / 2. };
                        if let Some((dx, t)) = snap1([e; 3], &tx, th) {
                            w = (w + fx * dx).max(1.);
                            cx += dx / 2.;
                            g.push((true, t));
                        }
                    }
                    if fy != 0. {
                        let e = if fy > 0. { cy + h / 2. } else { cy - h / 2. };
                        if let Some((dy, t)) = snap1([e; 3], &ty, th) {
                            h = (h + fy * dy).max(1.);
                            cy += dy / 2.;
                            g.push((false, t));
                        }
                    }
                }
            }
        }
        let l = &mut self.layers[i];
        l.cx = cx;
        l.cy = cy;
        l.w = w;
        l.h = h;
        l.rot = r;
        self.gd = g;
    }

    pub fn canvas_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        let mut zf: Option<f32> = None;
        let (mut z100, mut fit) = (false, false);
        let z0 = self.cv.z.max(0.01);
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} View zoom", ic::ZOOM));
            if ui.button("-").on_hover_text("Zoom out").clicked() {
                zf = Some(1. / 1.25);
            }
            let mut pc = z0 * 100.;
            if ui.add(DragValue::new(&mut pc).range(2.0..=6400.0).speed(1.0).suffix("%")).on_hover_text("Canvas zoom percentage (changes the view only)").changed() {
                zf = Some(pc / (z0 * 100.));
            }
            if ui.button("+").on_hover_text("Zoom in").clicked() {
                zf = Some(1.25);
            }
            if ui.button(format!("{} Fit", ic::FIT)).on_hover_text("Fit the whole canvas in view").clicked() {
                fit = true;
            }
            if ui.button("100%").on_hover_text("Show the canvas at actual pixel size").clicked() {
                z100 = true;
            }
            ui.separator();
            ui.selectable_value(&mut self.ct, CTool::Select, format!("{} Select", ic::CURSOR)).on_hover_text("Select, move and transform textures");
            ui.selectable_value(&mut self.ct, CTool::Erase, format!("{} Eraser", ic::ERASER)).on_hover_text("Erase parts of the selected texture (E)");
            if self.ct == CTool::Erase {
                ui.add(DragValue::new(&mut self.er_r).range(1.0..=500.0).suffix(" px")).on_hover_text("Brush radius in canvas pixels ([ and ] change it)");
            }
            ui.separator();
            ui.checkbox(&mut self.snap, format!("{} Snap", ic::SNAP)).on_hover_text("Snap textures to canvas edges, centre lines and other textures while moving or resizing");
            ui.label(format!("Canvas {}x{}", self.cw, self.ch));
        });
        let (resp, pt) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let o = resp.rect.min;
        let rs = resp.rect.size();
        let (cw, ch) = (self.cw as f32, self.ch as f32);
        if self.cv.z <= 0. || fit {
            self.cv.fit(rs, cw, ch);
        }
        if z100 {
            self.cv.z = 1.;
            self.cv.center(rs, cw, ch);
        }
        if let Some(f) = zf {
            self.cv.zoom(o, o + rs / 2., f);
        }
        let mut cv = self.cv;
        let nv = cv.nav(ui, &resp, o, false);
        self.cv = cv;
        if nv == 1 {
            self.note(ctx, "MMB drag", "Pan");
        } else if nv == 2 {
            self.note(ctx, "Wheel", "Zoom");
        }
        let vw = self.cv;
        pt.rect_filled(resp.rect, 0., pal().bg);
        let cr = Rect::from_min_size(vw.s(o, [0., 0.]), vec2(cw, ch) * vw.z);
        if self.bg {
            pt.rect_filled(cr, 0., self.bgc);
        } else {
            checker(&pt, cr, resp.rect);
        }
        let lp = pt.with_clip_rect(cr.intersect(resp.rect));
        for l in &self.layers {
            if l.vis {
                if let Some((_, t)) = self.ltx.get(&l.id) {
                    draw_layer(&lp, l, t.id(), &vw, o);
                }
            }
        }
        pt.rect_stroke(cr, 0., Stroke::new(1.0f32, Color32::from_gray(130)));
        let prim = PointerButton::Primary;
        let sh = ctx.input(|i| i.modifiers.shift);
        if self.kbd(ctx) {
            if ctx.input(|x| x.key_pressed(Key::E) && !x.modifiers.command) {
                self.ct = if self.ct == CTool::Erase { CTool::Select } else { CTool::Erase };
                self.md = None;
                self.dr = None;
                self.lp = None;
                self.gd.clear();
                self.note(ctx, "E", if self.ct == CTool::Erase { "Eraser tool" } else { "Select tool" });
            }
            if ctx.input(|x| x.key_pressed(Key::OpenBracket)) {
                self.er_r = (self.er_r - 4.).max(1.);
                self.note(ctx, "[", "Smaller brush");
            }
            if ctx.input(|x| x.key_pressed(Key::CloseBracket)) {
                self.er_r = (self.er_r + 4.).min(500.);
                self.note(ctx, "]", "Larger brush");
            }
        }
        if self.ct == CTool::Select && self.kbd(ctx) && self.md.is_none() && self.dr.is_none() {
            if let Some(i) = self.ls.filter(|&i| i < self.layers.len()) {
                if !self.layers[i].lock {
                    for (k, a, n, nm) in [(Key::G, Act::Move, "G", "Move"), (Key::R, Act::Rot, "R", "Rotate"), (Key::S, Act::Scale, "S", "Scale")] {
                        if ctx.input(|x| x.key_pressed(k) && !x.modifiers.command) {
                            if let Some(p) = ctx.input(|x| x.pointer.hover_pos()) {
                                let l = &self.layers[i];
                                self.md = Some(Drag { act: a, c: [l.cx, l.cy], w: l.w, h: l.h, r: l.rot, p: vw.i(o, p) });
                                self.note(ctx, n, nm);
                            }
                        }
                    }
                }
            }
        }
        if self.ct == CTool::Erase {
            self.erase(ctx, &resp, &pt, &vw, o);
        } else if let Some(d) = self.md {
            if let Some(p) = ctx.input(|x| x.pointer.hover_pos()) {
                self.apply(d, vw.i(o, p), sh);
            }
            let (en, es) = ctx.input(|x| (x.key_pressed(Key::Enter), x.key_pressed(Key::Escape)));
            if resp.clicked_by(prim) || en {
                self.md = None;
                self.gd.clear();
                self.note(ctx, "LMB", "Confirm transform");
            } else if es || resp.secondary_clicked() {
                self.restore(d);
                self.md = None;
                self.gd.clear();
                self.note(ctx, "Esc", "Cancel transform");
            }
        } else {
            let pp = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos());
            if resp.drag_started_by(prim) {
                if let Some(p) = pp {
                    let cp = vw.i(o, p);
                    let mut act = None;
                    if let Some(l) = self.ls.and_then(|i| self.layers.get(i)) {
                        if !l.lock {
                            act = hit_h(l, &vw, o, p);
                        }
                    }
                    if act.is_none() {
                        self.ls = self.layers.iter().rposition(|l| l.vis && hit(l, cp));
                        if let Some(i) = self.ls {
                            if !self.layers[i].lock {
                                act = Some(Act::Move);
                            }
                        }
                    }
                    if let (Some(a), Some(i)) = (act, self.ls) {
                        let l = &self.layers[i];
                        self.dr = Some(Drag { act: a, c: [l.cx, l.cy], w: l.w, h: l.h, r: l.rot, p: cp });
                        let nm = match a {
                            Act::Move => "Move texture",
                            Act::Rot => "Rotate texture",
                            Act::Scale => "Scale texture",
                            Act::Size(_, _) => "Resize texture",
                        };
                        self.note(ctx, "LMB drag", nm);
                    }
                }
            }
            if let Some(d) = self.dr {
                if resp.dragged_by(prim) {
                    if let Some(p) = resp.interact_pointer_pos() {
                        self.apply(d, vw.i(o, p), sh);
                    }
                }
                if resp.drag_stopped() {
                    self.dr = None;
                    self.gd.clear();
                }
            }
            if resp.clicked_by(prim) {
                if let Some(p) = resp.interact_pointer_pos() {
                    let on = self.ls.and_then(|i| self.layers.get(i)).map_or(false, |l| hit_h(l, &vw, o, p).is_some());
                    if !on {
                        self.ls = self.layers.iter().rposition(|l| l.vis && hit(l, vw.i(o, p)));
                        self.note(ctx, "LMB", "Select texture");
                    }
                }
            }
            if self.dr.is_some() {
                ctx.set_cursor_icon(CursorIcon::Grabbing);
            } else if let (Some(p), Some(l)) = (resp.hover_pos(), self.ls.and_then(|i| self.layers.get(i))) {
                if !l.lock {
                    if let Some(a) = hit_h(l, &vw, o, p) {
                        ctx.set_cursor_icon(cur_icon(a));
                    } else if hit(l, vw.i(o, p)) {
                        ctx.set_cursor_icon(CursorIcon::Grab);
                    }
                }
            }
        }
        for (v, t) in &self.gd {
            let (a, b) = if *v {
                let x = vw.s(o, [*t, 0.]).x;
                (pos2(x, resp.rect.min.y), pos2(x, resp.rect.max.y))
            } else {
                let y = vw.s(o, [0., *t]).y;
                (pos2(resp.rect.min.x, y), pos2(resp.rect.max.x, y))
            };
            pt.line_segment([a, b], Stroke::new(3.0f32, Color32::from_black_alpha(160)));
            pt.line_segment([a, b], Stroke::new(1.0f32, pal().ac));
        }
        if let Some(l) = self.ls.and_then(|i| self.layers.get(i)) {
            let q = quadp(l, &vw, o);
            let pl = pal();
            let col = if l.lock { pl.ln } else { pl.ac };
            pt.add(Shape::closed_line(q.to_vec(), Stroke::new(3.0f32, Color32::from_black_alpha(160))));
            pt.add(Shape::closed_line(q.to_vec(), Stroke::new(1.5f32, col)));
            if !l.lock && self.ct == CTool::Select {
                for hy in -1..=1i8 {
                    for hx in -1..=1i8 {
                        if hx != 0 || hy != 0 {
                            let r = Rect::from_center_size(hpos(l, &vw, o, hx, hy), vec2(9., 9.));
                            pt.rect_filled(r, 0., Color32::from_gray(245));
                            pt.rect_stroke(r, 0., Stroke::new(1.5f32, Color32::from_gray(20)));
                        }
                    }
                }
                let (t, r) = (hpos(l, &vw, o, 0, -1), rpos(l, &vw, o));
                pt.line_segment([t, r], Stroke::new(1.5f32, col));
                pt.circle_filled(r, 6., col);
                pt.circle_stroke(r, 6., Stroke::new(1.5f32, Color32::from_gray(20)));
            }
        }
    }
}
