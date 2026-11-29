use crate::app::{ctex, App};
use crate::geom::*;
use crate::icons as ic;
use crate::model::*;
use crate::theme::*;
use eframe::egui::{self, pos2, vec2, Align2, Color32, Context, CursorIcon, FontId, Mesh, Painter, PointerButton, Pos2, Rect, Sense, Shape, Stroke, Ui};

fn txt(pt: &Painter, p: Pos2, a: Align2, s: &str, c: Color32) {
    let f = FontId::proportional(16.);
    pt.text(p + vec2(1., 1.), a, s, f.clone(), Color32::BLACK);
    pt.text(p, a, s, f, c);
}

fn icon(pt: &Painter, r: Rect, t: Tool, c: Color32) {
    let q = |x: f32, y: f32| pos2(r.min.x + x * r.width(), r.min.y + y * r.height());
    let st = Stroke::new(1.5f32, c);
    match t {
        Tool::Hand => {
            pt.line_segment([q(0.5, 0.), q(0.5, 1.)], st);
            pt.line_segment([q(0., 0.5), q(1., 0.5)], st);
        }
        Tool::Rect => {
            pt.add(Shape::closed_line(vec![q(0.1, 0.2), q(0.9, 0.2), q(0.9, 0.8), q(0.1, 0.8)], st));
        }
        Tool::Ell => {
            let v: Vec<Pos2> = (0..24)
                .map(|k| {
                    let a = k as f32 / 24. * std::f32::consts::TAU;
                    q(0.5 + 0.45 * a.cos(), 0.5 + 0.33 * a.sin())
                })
                .collect();
            pt.add(Shape::closed_line(v, st));
        }
        Tool::Quad => {
            let v = vec![q(0.2, 0.2), q(0.9, 0.1), q(0.8, 0.9), q(0.1, 0.75)];
            pt.add(Shape::closed_line(v.clone(), st));
            for p in v {
                pt.circle_filled(p, 2., c);
            }
        }
        Tool::Poly => {
            pt.add(Shape::closed_line(vec![q(0.5, 0.05), q(0.95, 0.4), q(0.78, 0.92), q(0.22, 0.92), q(0.05, 0.4)], st));
        }
        Tool::Free => {
            pt.add(Shape::line(vec![q(0.1, 0.7), q(0.25, 0.3), q(0.4, 0.6), q(0.6, 0.2), q(0.8, 0.55), q(0.92, 0.35)], st));
        }
    }
}

fn tbtn(ui: &mut Ui, t: Tool, on: bool) -> egui::Response {
    let f = FontId::proportional(16.);
    let pl = pal();
    let tw = ui.painter().layout_no_wrap(t.name().to_string(), f.clone(), pl.tx).size().x;
    let (r, rs) = ui.allocate_exact_size(vec2(tw + 40., 28.), Sense::click());
    let (bg, fg, bd) = if on {
        (pl.sl, pl.td, pl.ac)
    } else if rs.hovered() {
        (pl.bh, pl.bf, pl.ac)
    } else {
        (pl.bt, pl.tx, pl.bd)
    };
    let p = ui.painter();
    p.rect_filled(r, 0., bg);
    p.rect_stroke(r, 0., Stroke::new(1.0f32, bd));
    icon(p, Rect::from_min_size(r.min + vec2(6., 5.), vec2(18., 18.)), t, fg);
    p.text(pos2(r.min.x + 30., r.center().y), Align2::LEFT_CENTER, t.name(), f, fg);
    rs.on_hover_text(t.tip())
}

fn fillp(pt: &Painter, v: &[Pos2], c: Color32) {
    let cr = pt.clip_rect();
    let y0 = v.iter().map(|p| p.y).fold(f32::MAX, f32::min).max(cr.min.y);
    let y1 = v.iter().map(|p| p.y).fold(f32::MIN, f32::max).min(cr.max.y);
    let mut m = Mesh::default();
    let mut y = y0 + 1.;
    while y < y1 {
        let mut xs: Vec<f32> = vec![];
        for i in 0..v.len() {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            if (a.y > y) != (b.y > y) {
                xs.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
            }
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for k in xs.chunks(2) {
            if k.len() == 2 {
                m.add_colored_rect(Rect::from_min_max(pos2(k[0], y - 1.), pos2(k[1], y + 1.)), c);
            }
        }
        y += 2.;
    }
    pt.add(Shape::mesh(m));
}

impl App {
    pub fn dsel(&self, pt: &Painter, vw: &Vw, o: Pos2, p: &[P], col: Color32, kind: Kind, act: bool, lb: &str) {
        let el = kind == Kind::Ell && p.len() == 4;
        let qs: Vec<P> = if el { ell_pts(p, 72) } else { p.to_vec() };
        let v: Vec<Pos2> = qs.iter().map(|x| vw.s(o, *x)).collect();
        let hs: Vec<Pos2> = if el { ell_h(p).iter().map(|x| vw.s(o, *x)).collect() } else { v.clone() };
        let cl = !act || kind == Kind::Free || el || (kind == Kind::Quad && v.len() == 4);
        if self.sfill && cl && v.len() > 2 {
            fillp(pt, &v, col.gamma_multiply(0.3));
        }
        if self.sgrid && kind == Kind::Quad && v.len() == 4 {
            let s = [[v[0].x, v[0].y], [v[1].x, v[1].y], [v[2].x, v[2].y], [v[3].x, v[3].y]];
            if let Some(m) = homog(&[[0., 0.], [1., 0.], [1., 1.], [0., 1.]], &s) {
                let g = Stroke::new(1.0f32, col.gamma_multiply(0.7));
                let q = |x: f64, y: f64| {
                    let (a, b) = apply(&m, x, y);
                    pos2(a as f32, b as f32)
                };
                for k in 1..3 {
                    let t = k as f64 / 3.;
                    pt.line_segment([q(t, 0.), q(t, 1.)], g);
                    pt.line_segment([q(0., t), q(1., t)], g);
                }
            }
        }
        if self.sout && v.len() > 1 {
            let a = Stroke::new(4.0f32, Color32::from_black_alpha(200));
            let b = Stroke::new(2.0f32, col);
            if v.len() > 2 && cl {
                pt.add(Shape::closed_line(v.clone(), a));
                pt.add(Shape::closed_line(v.clone(), b));
            } else {
                pt.add(Shape::line(v.clone(), a));
                pt.add(Shape::line(v.clone(), b));
            }
        }
        if act && el {
            let b: Vec<Pos2> = p.iter().map(|x| vw.s(o, *x)).collect();
            pt.add(Shape::closed_line(b, Stroke::new(1.0f32, col.gamma_multiply(0.5))));
        }
        if act && kind != Kind::Free {
            for (i, q) in hs.iter().enumerate() {
                pt.circle_filled(*q, 6., col);
                pt.circle_stroke(*q, 6., Stroke::new(1.5f32, Color32::BLACK));
                if kind == Kind::Quad {
                    txt(pt, *q + vec2(9., -6.), Align2::LEFT_BOTTOM, &(i + 1).to_string(), col);
                }
            }
        }
        let an = if el { Some(vw.s(o, p[0])) } else { v.first().copied() };
        if let Some(f) = an {
            txt(pt, f + vec2(8., -18.), Align2::LEFT_BOTTOM, lb, col);
        }
    }

    pub fn src_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        let mut rq = None;
        ui.horizontal_wrapped(|ui| {
            for i in 0..self.srcs.len() {
                let nm = format!("{} {}", ic::IMG, self.srcs[i].name);
                if ui.selectable_label(self.si == i, nm).clicked() && self.si != i {
                    self.si = i;
                    self.cancel();
                }
                if ui.small_button("×").on_hover_text("Remove this image from the project").clicked() {
                    rq = Some(self.srcs[i].id);
                }
            }
        });
        if let Some(id) = rq {
            self.ask_rm(id);
        }
        if self.srcs.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.);
                let (r, _) = ui.allocate_exact_size(vec2(96., 96.), Sense::hover());
                ic::logo(ui.painter(), r);
                ui.add_space(8.);
                ui.label("Drop images here or use File > Open Images");
                ui.label("Press F1 for help and shortcuts");
            });
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for t in Tool::ALL {
                if tbtn(ui, t, self.tool == t).clicked() {
                    self.tool = t;
                }
            }
        });
        let mut act = 0u8;
        ui.horizontal_wrapped(|ui| {
            if self.tool == Tool::Ell {
                ui.checkbox(&mut self.circ, "Circle").on_hover_text("Constrain to a perfect circle (Shift does the same while dragging)");
            }
            ui.checkbox(&mut self.sout, "Outline").on_hover_text("Show selection outlines");
            ui.checkbox(&mut self.sfill, "Fill").on_hover_text("Show a translucent fill inside selections");
            ui.checkbox(&mut self.sgrid, "Grid").on_hover_text("Show perspective grid lines inside 4-point selections");
            if let Some(c) = &self.cur {
                let (r, _) = ui.allocate_exact_size(vec2(12., 12.), Sense::hover());
                ui.painter().rect_filled(r, 0., c.col);
                ui.label(format!("{}  {}x{}", c.name, c.w, c.h));
                if ui.add_enabled(c.ok(), egui::Button::new("✓ OK")).on_hover_text("Confirm selection (Enter)").clicked() {
                    act = 1;
                }
                if ui.button("× Cancel").on_hover_text("Cancel selection (Esc)").clicked() {
                    act = 2;
                }
            }
        });
        if act == 1 {
            if self.commit().is_some() {
                self.note(ctx, "Click", "Confirm selection");
            }
        } else if act == 2 {
            self.cancel();
        }
        let hint: String = if let Some(c) = &self.cur {
            if c.ok() {
                "Drag points to adjust or drag inside to move. Enter confirms, Esc cancels.".into()
            } else if c.kind == Kind::Quad {
                format!("Place corner {} of 4", c.pts.len() + 1)
            } else {
                self.tool.hint().into()
            }
        } else if self.tool == Tool::Quad {
            "Place corner 1 of 4".into()
        } else {
            self.tool.hint().into()
        };
        ui.label(hint);
        let (resp, pt) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let o = resp.rect.min;
        let tool = self.tool;
        let hand = tool == Tool::Hand;
        let id = self.srcs[self.si].id;
        if !self.stex.contains_key(&id) {
            let t = ctex(ctx, &format!("s{id}"), &self.srcs[self.si].img);
            self.stex.insert(id, t);
        }
        let (iw, ih) = (self.srcs[self.si].img.width() as f32, self.srcs[self.si].img.height() as f32);
        let nv = {
            let vw = self.vws.entry(id).or_insert_with(Vw::new);
            if vw.z <= 0. {
                vw.fit(resp.rect.size(), iw, ih);
            }
            vw.nav(ui, &resp, o, hand)
        };
        if nv == 1 {
            self.note(ctx, if hand { "LMB drag" } else { "MMB drag" }, "Pan");
        } else if nv == 2 {
            self.note(ctx, "Wheel", "Zoom");
        }
        let vw = self.vws[&id];
        pt.rect_filled(resp.rect, 0., pal().bg);
        let r = Rect::from_min_size(vw.s(o, [0., 0.]), vec2(iw, ih) * vw.z);
        pt.image(self.stex[&id].id(), r, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE);
        for x in &self.srcs[self.si].sels {
            if self.edit != Some(x.id) {
                self.dsel(&pt, &vw, o, &x.pts, x.col, x.kind, false, &format!("{}  {}x{}", x.name, x.w, x.h));
            }
        }
        if resp.hovered() {
            ctx.set_cursor_icon(if hand { CursorIcon::Grab } else { CursorIcon::Crosshair });
        }
        let near = |c: &Sel, p: Pos2| c.hnd().iter().position(|q| vw.s(o, *q).distance(p) < 10.);
        let prim = PointerButton::Primary;
        let pos = resp.interact_pointer_pos();
        let sq = self.circ ^ ui.input(|i| i.modifiers.shift);
        if !hand {
            if resp.drag_started_by(prim) {
                if let Some(p) = ui.input(|i| i.pointer.press_origin()).or(pos) {
                    let ip = vw.i(o, p);
                    self.dpt = self.cur.as_ref().and_then(|c| near(c, p));
                    if self.dpt.is_none() && self.cur.as_ref().map_or(false, |c| c.ok() && c.inb(ip[0], ip[1])) {
                        self.dpt = Some(usize::MAX);
                    }
                    if self.dpt == Some(usize::MAX) {
                        self.note(ctx, "LMB drag", "Move selection");
                    } else if self.dpt.is_some() {
                        self.note(ctx, "LMB drag", "Move point");
                    } else if matches!(tool, Tool::Rect | Tool::Free | Tool::Ell) {
                        let k = match tool {
                            Tool::Free => Kind::Free,
                            Tool::Ell => Kind::Ell,
                            _ => Kind::Quad,
                        };
                        let mut n = match self.cur.take() {
                            Some(c) => c,
                            None => self.newsel(k),
                        };
                        n.kind = k;
                        n.pts = vec![ip];
                        self.anc = ip;
                        self.cur = Some(n);
                        self.mk = true;
                        self.note(ctx, "LMB drag", "Draw selection");
                    }
                }
            }
            if resp.dragged_by(prim) {
                if let Some(p) = pos {
                    let ip = vw.i(o, p);
                    let anc = self.anc;
                    let dl = resp.drag_delta() / vw.z;
                    if let Some(i) = self.dpt {
                        if let Some(c) = &mut self.cur {
                            if i == usize::MAX {
                                c.mv([dl.x, dl.y]);
                            } else {
                                c.drag(i, ip, sq);
                            }
                            if c.auto {
                                c.fit();
                            }
                            self.pd = true;
                        }
                    } else if self.mk {
                        if let Some(c) = &mut self.cur {
                            if c.kind == Kind::Free {
                                let l = *c.pts.last().unwrap();
                                if dist(l, ip) * vw.z > 3. {
                                    c.pts.push(ip);
                                }
                            } else {
                                let (mut dx, mut dy) = (ip[0] - anc[0], ip[1] - anc[1]);
                                if c.kind == Kind::Ell && sq {
                                    let s = dx.abs().max(dy.abs());
                                    dx = if dx < 0. { -s } else { s };
                                    dy = if dy < 0. { -s } else { s };
                                }
                                let b = [anc[0] + dx, anc[1] + dy];
                                c.pts = vec![anc, [b[0], anc[1]], b, [anc[0], b[1]]];
                                if c.auto {
                                    c.fit();
                                }
                            }
                            self.pd = true;
                        }
                    }
                }
            }
            if resp.drag_stopped() {
                if self.mk {
                    self.mk = false;
                    let bad = self.cur.as_ref().map_or(true, |c| c.pts.len() < 3 || (matches!(c.kind, Kind::Quad | Kind::Ell) && dist(c.pts[0], c.pts[2]) * vw.z < 6.));
                    if bad {
                        self.cur = None;
                    } else if let Some(c) = &mut self.cur {
                        if c.auto {
                            c.fit();
                        }
                    }
                }
                self.dpt = None;
                self.pd = true;
            }
            if resp.clicked_by(prim) && matches!(tool, Tool::Quad | Tool::Poly) {
                if let Some(p) = pos {
                    let k = if tool == Tool::Quad { Kind::Quad } else { Kind::Poly };
                    let ip = vw.i(o, p);
                    let on = self.cur.as_ref().map_or(false, |c| near(c, p).is_some());
                    let full = self.cur.as_ref().map_or(false, |c| c.kind == Kind::Quad && c.pts.len() >= 4);
                    let mut c = match self.cur.take() {
                        Some(c) if c.kind == k => c,
                        Some(mut c) => {
                            c.kind = k;
                            c.pts.clear();
                            c
                        }
                        None => self.newsel(k),
                    };
                    if !(on || full) {
                        c.pts.push(ip);
                        if c.auto && c.ok() {
                            c.fit();
                        }
                        self.pd = true;
                        let n = c.pts.len();
                        self.cur = Some(c);
                        self.note(ctx, "LMB", if k == Kind::Quad { if n >= 4 { "Corner 4 placed" } else { "Place corner" } } else { "Add vertex" });
                    } else {
                        self.cur = Some(c);
                    }
                }
            }
            if resp.secondary_clicked() {
                let e = self.cur.as_mut().map_or(false, |c| {
                    c.pts.pop();
                    c.pts.is_empty()
                });
                if e {
                    self.cur = None;
                }
                self.pd = true;
                self.note(ctx, "RMB", "Remove last point");
            }
        }
        if let Some(c) = &self.cur {
            self.dsel(&pt, &vw, o, &c.pts, c.col, c.kind, true, &format!("{}  {}x{}", c.name, c.w, c.h));
            if let (Some(h), Some(l)) = (resp.hover_pos(), c.pts.last()) {
                if !c.ok() && !self.mk && matches!(tool, Tool::Quad | Tool::Poly) {
                    pt.line_segment([vw.s(o, *l), h], Stroke::new(1.5f32, c.col.gamma_multiply(0.6)));
                }
            }
        }
    }
}
