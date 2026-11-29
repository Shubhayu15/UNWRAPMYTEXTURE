use crate::app::App;
use crate::icons as ic;
use crate::model::*;
use eframe::egui::{self, vec2, Context, DragValue, Sense, Ui};

impl App {
    pub fn side(&mut self, ui: &mut Ui, ctx: &Context) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::CollapsingHeader::new(format!("{} SELECTION", ic::SELC)).default_open(true).show(ui, |ui| self.sel_ui(ui, ctx));
            egui::CollapsingHeader::new(format!("{} CANVAS", ic::FRAME)).default_open(true).show(ui, |ui| self.canvas_cfg(ui));
            egui::CollapsingHeader::new(format!("{} TEXTURES", ic::TEX)).default_open(true).show(ui, |ui| self.layers_ui(ui));
            egui::CollapsingHeader::new(format!("{} TRANSFORM", ic::MOVE)).default_open(true).show(ui, |ui| self.tf_ui(ui));
            egui::CollapsingHeader::new(format!("{} ADJUSTMENTS", ic::ADJ)).default_open(true).show(ui, |ui| self.adj_ui(ui));
            egui::CollapsingHeader::new(format!("{} ERASER", ic::ERASER)).default_open(true).show(ui, |ui| self.er_ui(ui));
            egui::CollapsingHeader::new(format!("{} EXPORT", ic::EXPORT)).default_open(false).show(ui, |ui| self.export_ui(ui));
        });
    }

    fn sel_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        if self.srcs.is_empty() {
            ui.label("No image loaded.");
            return;
        }
        ui.checkbox(&mut self.auto, "Auto-add to canvas").on_hover_text("When on, confirming a selection extracts it and adds it to the canvas as a new texture");
        let mut act = 0u8;
        let lk = self.lock;
        let mut lock = self.lock;
        if let Some(c) = &mut self.cur {
            ui.text_edit_singleline(&mut c.name);
            ui.horizontal(|ui| {
                let r = c.w as f32 / c.h as f32;
                ui.label("W");
                if ui.add(DragValue::new(&mut c.w).range(1..=16384)).on_hover_text("Output width in pixels").changed() {
                    c.auto = false;
                    if lk {
                        c.h = ((c.w as f32 / r).round() as u32).max(1);
                    }
                }
                ui.label("H");
                if ui.add(DragValue::new(&mut c.h).range(1..=16384)).on_hover_text("Output height in pixels").changed() {
                    c.auto = false;
                    if lk {
                        c.w = ((c.h as f32 * r).round() as u32).max(1);
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut lock, "Lock aspect");
                if ui.checkbox(&mut c.auto, "Auto size").on_hover_text("Derive the output size from the selection shape").changed() && c.auto {
                    c.fit();
                }
            });
            if !c.ok() {
                ui.label("Selection incomplete.");
            }
        } else {
            ui.label("Draw a selection on the source image.");
        }
        self.lock = lock;
        if let Some(t) = &self.prev {
            ui.add(egui::Image::new(t));
        }
        if self.cur.is_some() {
            ui.horizontal(|ui| {
                if ui.button("✓ Confirm").on_hover_text("Confirm the selection (Enter)").clicked() {
                    act = 1;
                }
                if ui.button("× Cancel").on_hover_text("Discard the selection (Esc)").clicked() {
                    act = 2;
                }
            });
            if !self.auto && ui.button("Add to canvas").on_hover_text("Extract this selection and add it as a new texture").clicked() {
                act = 3;
            }
            if ui.add_enabled(self.ls.is_some(), egui::Button::new("Update selected texture")).on_hover_text("Replace the selected canvas texture with this selection").clicked() {
                act = 4;
            }
        }
        match act {
            1 => {
                if self.commit().is_some() {
                    self.note(ctx, "Click", "Confirm selection");
                }
            }
            2 => self.cancel(),
            3 => {
                if let Some((s, i, _)) = self.store() {
                    self.add_layer(s, i);
                }
            }
            4 => {
                if let Some(li) = self.ls.filter(|&i| i < self.layers.len()) {
                    if let Some((s, i, _)) = self.store() {
                        self.upd(li, s, i);
                    }
                }
            }
            _ => {}
        }
        ui.separator();
        ui.label("Selections in this image");
        let si = self.si;
        let mut a: Option<(u8, u64)> = None;
        for x in &self.srcs[si].sels {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(10., 10.), Sense::hover());
                ui.painter().rect_filled(r, 0., x.col);
                ui.label(format!("{} {}x{}", x.name, x.w, x.h));
                if ui.small_button("Edit").on_hover_text("Reopen this selection for editing").clicked() {
                    a = Some((1, x.id));
                }
                if ui.small_button("+").on_hover_text("Add this selection to the canvas again").clicked() {
                    a = Some((2, x.id));
                }
                if ui.small_button("×").on_hover_text("Delete this selection").clicked() {
                    a = Some((3, x.id));
                }
            });
        }
        if let Some((k, id)) = a {
            match k {
                1 => {
                    if let Some(x) = self.srcs[si].sels.iter().find(|x| x.id == id) {
                        self.cur = Some(x.clone());
                        self.edit = Some(id);
                        self.pd = true;
                    }
                }
                2 => self.add_layer(si, id),
                _ => self.srcs[si].sels.retain(|x| x.id != id),
            }
        }
    }

    fn canvas_cfg(&mut self, ui: &mut Ui) {
        ui.label("Canvas size (output texture sheet)");
        ui.horizontal(|ui| {
            ui.label("W");
            let a = ui.add(DragValue::new(&mut self.cw).range(1..=16384));
            ui.label("H");
            let b = ui.add(DragValue::new(&mut self.ch).range(1..=16384));
            if a.changed() || b.changed() {
                self.cv.z = 0.;
            }
        });
        ui.horizontal_wrapped(|ui| {
            for n in [128u32, 256, 512, 1024, 2048, 4096] {
                if ui.small_button(n.to_string()).on_hover_text("Square preset").clicked() {
                    self.cw = n;
                    self.ch = n;
                    self.cv.z = 0.;
                }
            }
        });
        ui.checkbox(&mut self.bg, "Solid background");
        if self.bg {
            ui.color_edit_button_srgba(&mut self.bgc);
        }
        ui.horizontal(|ui| {
            ui.label("Snap distance");
            ui.add(DragValue::new(&mut self.thr).range(1.0..=64.0).suffix(" px")).on_hover_text("How close an edge must be before it snaps");
        });
        if ui.button(format!("{} Pack textures", ic::PACK)).on_hover_text("Arrange all textures in rows from the top-left").clicked() {
            self.pack();
        }
    }

    fn layers_ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Find");
            ui.text_edit_singleline(&mut self.find);
        });
        let q = self.find.to_lowercase();
        let cur = self.ls;
        let mut pick = None;
        for i in (0..self.layers.len()).rev() {
            let sn = self.srcs.iter().find(|s| s.id == self.layers[i].src).map_or("?".to_string(), |s| s.name.clone());
            let l = &mut self.layers[i];
            if !q.is_empty() && !l.name.to_lowercase().contains(&q) {
                continue;
            }
            let tx = self.ltx.get(&l.id).map(|e| e.1.clone());
            ui.horizontal(|ui| {
                ui.checkbox(&mut l.vis, "").on_hover_text("Show or hide this texture");
                if let Some(t) = &tx {
                    ui.add(egui::Image::new(t).max_size(vec2(28., 28.)));
                }
                let t = format!("{} {}x{}", l.name, l.base.width(), l.base.height());
                if ui.selectable_label(cur == Some(i), t).on_hover_text(format!("from {sn}")).clicked() {
                    pick = Some(i);
                }
            });
        }
        if pick.is_some() {
            self.ls = pick;
        }
        if self.layers.is_empty() {
            ui.label("No textures yet.");
        }
    }

    fn tf_ui(&mut self, ui: &mut Ui) {
        let Some(i) = self.ls.filter(|&i| i < self.layers.len()) else {
            ui.label("Select a texture on the canvas.");
            return;
        };
        let lk = self.ll;
        let mut ll = self.ll;
        {
            let l = &mut self.layers[i];
            ui.text_edit_singleline(&mut l.name);
            ui.label("Texture size and position (canvas pixels)");
            egui::Grid::new("lgrid").num_columns(4).show(ui, |ui| {
                ui.label("X");
                ui.add(DragValue::new(&mut l.cx)).on_hover_text("Centre X");
                ui.label("Y");
                ui.add(DragValue::new(&mut l.cy)).on_hover_text("Centre Y");
                ui.end_row();
                let r = l.w / l.h;
                ui.label("W");
                if ui.add(DragValue::new(&mut l.w).range(1.0..=16384.0)).changed() && lk {
                    l.h = l.w / r;
                }
                ui.label("H");
                if ui.add(DragValue::new(&mut l.h).range(1.0..=16384.0)).changed() && lk {
                    l.w = l.h * r;
                }
                ui.end_row();
                ui.label("Rot");
                ui.add(DragValue::new(&mut l.rot).suffix("°"));
                ui.end_row();
            });
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut ll, "Lock aspect").on_hover_text("Keep the width to height ratio while resizing (Shift toggles while dragging)");
                ui.toggle_value(&mut l.fx, format!("{} Flip H", ic::FH));
                ui.toggle_value(&mut l.fy, format!("{} Flip V", ic::FV));
                ui.toggle_value(&mut l.lock, format!("{} Lock", ic::LOCK)).on_hover_text("Prevent moving or transforming this texture");
            });
        }
        self.ll = ll;
        let mut act = 0u8;
        ui.horizontal_wrapped(|ui| {
            if ui.button(format!("{} Reset transform", ic::UNDO)).on_hover_text("Restore the position, size and rotation this texture had when first added, and clear flips").clicked() {
                act = 8;
            }
            if ui.button(format!("{} Rotate 90", ic::REDO)).clicked() {
                act = 1;
            }
            if ui.button("Up").on_hover_text("Bring forward").clicked() {
                act = 2;
            }
            if ui.button("Down").on_hover_text("Send backward").clicked() {
                act = 3;
            }
            if ui.button(format!("{} Duplicate", ic::DUP)).clicked() {
                act = 4;
            }
            if ui.button(format!("{} Delete", ic::DEL)).on_hover_text("Delete texture (X)").clicked() {
                act = 5;
            }
            if ui.button(format!("{} Reopen source", ic::SELC)).on_hover_text("Open the original selection for editing").clicked() {
                act = 6;
            }
        });
        match act {
            1 => self.layers[i].rot += 90.,
            2 => {
                if i + 1 < self.layers.len() {
                    self.layers.swap(i, i + 1);
                    self.ls = Some(i + 1);
                }
            }
            3 => {
                if i > 0 {
                    self.layers.swap(i, i - 1);
                    self.ls = Some(i - 1);
                }
            }
            4 => self.dup(),
            5 => self.del(),
            6 => {
                let (sr, se) = (self.layers[i].src, self.layers[i].sel);
                let k = self.srcs.iter().position(|s| s.id == sr);
                let x = k.and_then(|k| self.srcs[k].sels.iter().find(|x| x.id == se).cloned());
                match (k, x) {
                    (Some(k), Some(x)) => {
                        self.si = k;
                        self.cur = Some(x);
                        self.edit = Some(se);
                        self.pd = true;
                    }
                    _ => self.msg = "Source selection no longer exists".into(),
                }
            }
            8 => self.reset_tf(),
            _ => {}
        }
    }

    fn adj_ui(&mut self, ui: &mut Ui) {
        let Some(i) = self.ls.filter(|&i| i < self.layers.len()) else {
            ui.label("Select a texture to adjust it.");
            return;
        };
        let mut rs = false;
        let a = &mut self.layers[i].adj;
        ui.spacing_mut().slider_width = 150.;
        ui.label("Brightness");
        ui.horizontal(|ui| {
            ui.add(egui::Slider::new(&mut a.br, -100.0..=100.0));
            if ui.small_button("Reset").on_hover_text("Reset brightness").clicked() {
                a.br = 0.;
            }
        });
        ui.label("Contrast");
        ui.horizontal(|ui| {
            ui.add(egui::Slider::new(&mut a.ct, -100.0..=100.0));
            if ui.small_button("Reset").on_hover_text("Reset contrast").clicked() {
                a.ct = 0.;
            }
        });
        ui.checkbox(&mut a.inv, "Invert").on_hover_text("Invert the colours of this texture");
        ui.checkbox(&mut a.bw, "Black and white").on_hover_text("Convert this texture to grayscale");
        ui.checkbox(&mut a.px, "Pixelation").on_hover_text("Reduce the texture to large pixel blocks");
        ui.horizontal(|ui| {
            ui.add_enabled(a.px, egui::Slider::new(&mut a.pz, 1..=64).text("block"));
            if ui.small_button("Reset").on_hover_text("Reset pixel block size").clicked() {
                a.pz = 8;
            }
        });
        if ui.button(format!("{} Reset all adjustments", ic::UNDO)).on_hover_text("Clear every adjustment on this texture").clicked() {
            rs = true;
        }
        if rs {
            self.reset_adj();
        }
    }

    fn export_ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.fmt, Fmt::Png, "PNG");
            ui.selectable_value(&mut self.fmt, Fmt::Jpg, "JPEG");
            ui.selectable_value(&mut self.fmt, Fmt::Webp, "WebP");
        });
        ui.checkbox(&mut self.rs, "Resize on export");
        if self.rs {
            ui.horizontal(|ui| {
                ui.add(DragValue::new(&mut self.ex).range(1..=16384));
                ui.label("x");
                ui.add(DragValue::new(&mut self.ey).range(1..=16384));
            });
            ui.horizontal_wrapped(|ui| {
                for n in [256u32, 512, 1024, 2048, 4096] {
                    if ui.small_button(n.to_string()).on_hover_text("Power-of-two preset").clicked() {
                        self.ex = n;
                        self.ey = n;
                    }
                }
            });
        }
        if ui.button(format!("{} Export canvas", ic::EXPORT)).clicked() {
            self.exp_canvas();
        }
        if ui.button(format!("{} Export selected texture", ic::EXPORT)).clicked() {
            self.exp_layer();
        }
        if ui.button(format!("{} Export all textures", ic::EXPORT)).clicked() {
            self.exp_all();
        }
    }
}
