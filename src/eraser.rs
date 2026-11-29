use crate::app::App;
use crate::geom::*;
use crate::icons as ic;
use crate::model::*;
use crate::theme::*;
use eframe::egui::{self, vec2, Align2, Color32, Context, CursorIcon, DragValue, FontId, Painter, Pos2, Response, Stroke, Ui};
use std::sync::Arc;

fn stamp(m: &mut [u8], iw: usize, ih: usize, u: f32, v: f32, sx: f32, sy: f32, r: f32) {
    let (rx, ry) = (r / sx + 1., r / sy + 1.);
    let x0 = (u - rx).floor().max(0.) as usize;
    let x1 = ((u + rx).ceil().max(0.) as usize).min(iw);
    let y0 = (v - ry).floor().max(0.) as usize;
    let y1 = ((v + ry).ceil().max(0.) as usize).min(ih);
    for y in y0..y1 {
        for x in x0..x1 {
            let (dx, dy) = ((x as f32 + 0.5 - u) * sx, (y as f32 + 0.5 - v) * sy);
            let k = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0., 1.);
            if k > 0. {
                let o = &mut m[y * iw + x];
                *o = (*o as f32 * (1. - k)) as u8;
            }
        }
    }
}

impl App {
    pub fn erase(&mut self, ctx: &Context, resp: &Response, pt: &Painter, vw: &Vw, o: Pos2) {
        let p = pal();
        let down = ctx.input(|i| i.pointer.primary_down());
        let sel = self.ls.filter(|&i| i < self.layers.len() && self.layers[i].vis && !self.layers[i].lock);
        if let Some(h) = resp.hover_pos() {
            let r = self.er_r * vw.z;
            let col = if sel.is_some() { p.ac } else { Color32::GRAY };
            pt.circle_stroke(h, r, Stroke::new(3.0f32, Color32::from_black_alpha(170)));
            pt.circle_stroke(h, r, Stroke::new(1.5f32, col));
            pt.circle_filled(h, 1.5, col);
            let (tp, tf) = (h + vec2(r + 6., -r - 4.), FontId::proportional(16.));
            let lb = format!("R {:.0}px", self.er_r);
            pt.text(tp + vec2(1., 1.), Align2::LEFT_BOTTOM, &lb, tf.clone(), Color32::BLACK);
            pt.text(tp, Align2::LEFT_BOTTOM, &lb, tf, col);
            ctx.set_cursor_icon(CursorIcon::None);
        }
        let cp = ctx.input(|i| i.pointer.latest_pos());
        if down && (resp.hovered() || self.lp.is_some()) {
            match (sel, cp) {
                (Some(i), Some(c)) => {
                    let q = vw.i(o, c);
                    let a = self.lp.unwrap_or(q);
                    self.dab(i, a, q);
                    self.lp = Some(q);
                    self.note(ctx, "LMB drag", "Erase");
                }
                _ => {
                    self.lp = None;
                    if resp.hovered() {
                        self.msg = "Select an unlocked texture with the Select tool first".into();
                    }
                }
            }
        } else {
            self.lp = None;
        }
    }

    fn dab(&mut self, i: usize, a: P, b: P) {
        let l = &self.layers[i];
        let (cx, cy, w, h, rot, fx, fy) = (l.cx, l.cy, l.w, l.h, l.rot, l.fx, l.fy);
        let (iw, ih) = (l.base.width() as usize, l.base.height() as usize);
        if iw == 0 || ih == 0 || w <= 0. || h <= 0. {
            return;
        }
        let r = self.er_r;
        let (sx, sy) = (w / iw as f32, h / ih as f32);
        let (s, c) = rot.to_radians().sin_cos();
        let to = |p: P| {
            let (dx, dy) = (p[0] - cx, p[1] - cy);
            let (lx, ly) = (dx * c + dy * s, -dx * s + dy * c);
            let mut u = lx / w + 0.5;
            let mut v = ly / h + 0.5;
            if fx {
                u = 1. - u;
            }
            if fy {
                v = 1. - v;
            }
            (u * iw as f32, v * ih as f32)
        };
        let n = ((dist(a, b) / (r / 4.).max(0.5)).ceil() as usize).max(1);
        let l = &mut self.layers[i];
        let er = l.er.get_or_insert_with(|| Arc::new(vec![255u8; iw * ih]));
        let m = Arc::make_mut(er);
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (u, v) = to([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            stamp(m, iw, ih, u, v, sx, sy, r);
        }
        self.nid += 1;
        self.layers[i].ev = self.nid;
    }

    pub fn er_ui(&mut self, ui: &mut Ui) {
        ui.label("Erase parts of the selected texture on the canvas. The source photo and the extracted image are never changed.");
        let on = self.ct == CTool::Erase;
        if ui.selectable_label(on, format!("{} Eraser tool", ic::ERASER)).on_hover_text("Toggle the eraser (E). Drag over the selected texture to erase it.").clicked() {
            self.ct = if on { CTool::Select } else { CTool::Erase };
            self.lp = None;
        }
        ui.label("Brush radius (canvas pixels)");
        ui.horizontal(|ui| {
            ui.add(egui::Slider::new(&mut self.er_r, 1.0..=500.0).show_value(false));
            ui.add(DragValue::new(&mut self.er_r).range(1.0..=500.0).suffix(" px"));
        });
        let has = self.ls.and_then(|i| self.layers.get(i)).map_or(false, |l| l.er.is_some());
        let mut act = 0u8;
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(has, egui::Button::new(format!("{} Reset erasing", ic::UNDO))).on_hover_text("Restore everything erased from the selected texture").clicked() {
                act = 1;
            }
            if ui.add_enabled(!self.undo.is_empty(), egui::Button::new(format!("{} Undo", ic::UNDO))).on_hover_text("Undo the last erase (Ctrl+Z)").clicked() {
                act = 2;
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(format!("{} Redo", ic::REDO))).on_hover_text("Redo (Ctrl+Y)").clicked() {
                act = 3;
            }
        });
        if act == 1 {
            if let Some(i) = self.ls.filter(|&i| i < self.layers.len()) {
                self.nid += 1;
                let l = &mut self.layers[i];
                l.er = None;
                l.ev = self.nid;
                self.msg = "Erasing reset".into();
            }
        } else if act == 2 {
            self.req = 1;
        } else if act == 3 {
            self.req = 2;
        }
    }
}
