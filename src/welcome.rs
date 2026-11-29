use crate::app::App;
use crate::icons as ic;
use crate::theme::*;
use eframe::egui::{self, vec2, Align2, Color32, Context, Id, Key, Order, RichText, Sense};

const SHORT: [(&str, &str); 8] = [
    ("Enter", "Confirm selection"),
    ("Esc", "Cancel"),
    ("Ctrl+Z", "Undo"),
    ("Ctrl+Y", "Redo"),
    ("G R S", "Move, rotate, scale"),
    ("E", "Eraser tool"),
    ("X", "Delete texture"),
    ("F1", "Help, all shortcuts"),
];

impl App {
    pub fn welcome(&mut self, ctx: &Context) {
        if !self.wel {
            return;
        }
        let r = ctx.screen_rect();
        egui::Area::new(Id::new("wblock")).order(Order::Foreground).fixed_pos(r.min).show(ctx, |ui| {
            let (rc, _) = ui.allocate_exact_size(r.size(), Sense::click_and_drag());
            ui.painter().rect_filled(rc, 0., Color32::from_rgba_unmultiplied(0, 0, 0, 170));
        });
        let p = pal();
        let mut go = false;
        egui::Window::new("welcome").title_bar(false).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0., 0.]).order(Order::Tooltip).show(ctx, |ui| {
            ui.set_width(520.);
            ui.vertical_centered(|ui| {
                let (lr, _) = ui.allocate_exact_size(vec2(96., 96.), Sense::hover());
                ic::logo(ui.painter(), lr);
                ui.add_space(6.);
                ui.heading("Welcome to UNWRAPMYTEXTURE");
                ui.label(format!("Version {VER} - photo to texture workstation"));
                ui.label("Created by Shubhayu15");
                ui.hyperlink_to("github.com/Shubhayu15", "https://github.com/Shubhayu15");
            });
            ui.separator();
            ui.label(format!("{} 1. Drop or open a photo", ic::IMG));
            ui.label(format!("{} 2. Pick a tool and select a surface", ic::SELC));
            ui.label(format!("{} 3. Press Enter: the texture lands on the canvas", ic::TEX));
            ui.label(format!("{} 4. Arrange, adjust, then export", ic::EXPORT));
            ui.separator();
            ui.label("Useful shortcuts");
            egui::Grid::new("wk").num_columns(4).spacing([14., 6.]).show(ui, |ui| {
                for r in 0..4 {
                    for c in 0..2 {
                        let (k, a) = SHORT[r * 2 + c];
                        ui.label(RichText::new(k).color(p.ac));
                        ui.label(a);
                    }
                    ui.end_row();
                }
            });
            ui.separator();
            ui.checkbox(&mut self.wsh, "Show this screen on startup");
            if ui.add_sized([ui.available_width(), 32.], egui::Button::new("Continue  >")).on_hover_text("Enter or Space also continues").clicked() {
                go = true;
            }
        });
        if go || ctx.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space) || i.key_pressed(Key::Escape)) {
            self.wel = false;
            save_cfg(self.th, self.wsh);
        }
    }
}
