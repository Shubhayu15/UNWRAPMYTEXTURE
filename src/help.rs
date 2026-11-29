use crate::app::App;
use crate::icons as ic;
use crate::theme::*;
use eframe::egui::{self, vec2, Context, RichText, Sense};

const TOPICS: [(&str, &str); 7] = [
    (
        "Overview",
        "UNWRAPMYTEXTURE turns photographs into texture sheets.\n1. Open or drop photos into the left workspace.\n2. Select a surface and press Enter.\n3. The straightened texture appears on the canvas at right.\n4. Move, stretch, rotate, adjust and erase it, then export.",
    ),
    (
        "Selection tools",
        "4-Point: click 4 corners; perspective is corrected.\nRectangle: drag a box, then move its corners.\nEllipse: drag out an oval. Shift or the Circle box gives a perfect circle. Drag handles to resize, drag inside to move.\nPolygon: click vertices, Enter closes the shape.\nLasso: drag around a shape, release to close.\nHand: pan the view. Wheel zooms, middle mouse pans.\nUse Outline, Fill and Grid to change how selections look.",
    ),
    (
        "Four-point perspective",
        "Click the 4 corners of a surface in order around its edge.\nPoints are numbered 1 to 4. Drag any point to adjust it.\nThe preview on the right updates live.\nW and H set the output size; Auto size follows the shape.\nEnter or the tick button confirms. Esc cancels.\nRight-click removes the last placed point.",
    ),
    (
        "Extraction workflow",
        "Confirming a selection extracts it and adds it to the canvas as a new texture with a unique name.\nEllipse selections keep transparency outside the oval.\nTurn off Auto-add to canvas to add textures manually.\nEdit reopens a selection; confirming it updates linked textures.\nThe original photograph is never modified.",
    ),
    (
        "Canvas transform",
        "Click a texture to select it. Drag its body to move it.\nDrag corner or edge handles to stretch freely.\nDrag the round handle to rotate (Shift snaps to 15 degrees).\nLock aspect (or hold Shift) keeps proportions.\nSnap aligns to canvas edges, centre lines and other textures.\nReset transform restores the state when first added.\nView zoom only changes how you see the canvas.",
    ),
    (
        "Adjustments",
        "Select a texture, then use the ADJUSTMENTS panel.\nBrightness and Contrast sliders, Invert, Black and white, and Pixelation are all non-destructive.\nThe extracted image is kept at full resolution; effects are applied on top.\nReset buttons clear one control or all of them.",
    ),
    (
        "Eraser",
        "Press E or pick Eraser on the canvas toolbar, or use the ERASER panel.\nDrag over the selected texture to erase it. The brush follows the texture's position, rotation and scale at any zoom.\nBrush radius is in canvas pixels: use the slider, the number box, or [ and ].\nErasing is reversible: Undo, or Reset erasing.\nThe source photo and extracted image are never touched.",
    ),
];

const KEYS: [(&str, &str); 17] = [
    ("F1", "Open help and shortcuts"),
    ("Enter", "Confirm selection"),
    ("Esc", "Cancel selection or transform"),
    ("Ctrl + Z", "Undo"),
    ("Ctrl + Y", "Redo"),
    ("Ctrl + Shift + Z", "Redo"),
    ("G", "Move selected texture"),
    ("R", "Rotate selected texture"),
    ("S", "Scale selected texture"),
    ("E", "Toggle eraser tool"),
    ("[ / ]", "Smaller / larger eraser brush"),
    ("X / Del", "Delete selected texture"),
    ("Shift (dragging)", "Circle, aspect lock, snap rotation"),
    ("Enter (G, R, S)", "Confirm the transform"),
    ("Esc (G, R, S)", "Cancel the transform"),
    ("Wheel", "Zoom"),
    ("Middle drag", "Pan"),
];

const MOUSE: [(&str, &str); 6] = [
    ("Left click", "Place points, select textures"),
    ("Left drag", "Draw selections, move points, transform"),
    ("Middle drag", "Pan the view"),
    ("Right click", "Remove last point"),
    ("Wheel", "Zoom the view"),
    ("Drag and drop", "Import images"),
];

impl App {
    pub fn menu(&mut self, ctx: &Context) {
        egui::TopBottomPanel::top("mb").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                let (lr, _) = ui.allocate_exact_size(vec2(22., 22.), Sense::hover());
                ic::logo(ui.painter(), lr);
                ui.menu_button(format!("{} File", ic::OPEN), |ui| {
                    if ui.button(format!("{} Open Images...", ic::OPEN)).clicked() {
                        self.open();
                        ui.close_menu();
                    }
                    if ui.button(format!("{} Welcome Screen", ic::INFO)).clicked() {
                        self.wel = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button(format!("{} Edit", ic::UNDO), |ui| {
                    if ui.add_enabled(!self.undo.is_empty(), egui::Button::new(format!("{} Undo   Ctrl+Z", ic::UNDO))).clicked() {
                        self.req = 1;
                        ui.close_menu();
                    }
                    if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(format!("{} Redo   Ctrl+Y", ic::REDO))).clicked() {
                        self.req = 2;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(format!("{} Duplicate Texture", ic::DUP)).clicked() {
                        self.dup();
                        ui.close_menu();
                    }
                    if ui.button(format!("{} Delete Texture   X", ic::DEL)).clicked() {
                        self.del();
                        ui.close_menu();
                    }
                });
                ui.menu_button(format!("{} Selection", ic::SELC), |ui| {
                    if ui.button("✓ Confirm   Enter").clicked() {
                        self.commit();
                        ui.close_menu();
                    }
                    if ui.button("× Cancel   Esc").clicked() {
                        self.cancel();
                        ui.close_menu();
                    }
                    ui.checkbox(&mut self.auto, "Auto-add to canvas");
                });
                ui.menu_button(format!("{} Texture", ic::TEX), |ui| {
                    if ui.button(format!("{} Reset Transform", ic::UNDO)).clicked() {
                        self.reset_tf();
                        ui.close_menu();
                    }
                    if ui.button(format!("{} Reset Adjustments", ic::UNDO)).clicked() {
                        self.reset_adj();
                        ui.close_menu();
                    }
                });
                ui.menu_button(format!("{} Canvas", ic::FRAME), |ui| {
                    if ui.button(format!("{} Pack Textures", ic::PACK)).clicked() {
                        self.pack();
                        ui.close_menu();
                    }
                    if ui.button(format!("{} Fit View", ic::FIT)).clicked() {
                        self.cv.z = 0.;
                        ui.close_menu();
                    }
                    ui.checkbox(&mut self.snap, "Snapping");
                });
                ui.menu_button(format!("{} View", ic::EYE), |ui| {
                    ui.label(format!("{} Colour theme", ic::THEME));
                    for (i, n) in NAMES.iter().enumerate() {
                        if ui.selectable_label(self.th == i as u8, *n).clicked() {
                            self.set_theme(ctx, i as u8);
                        }
                    }
                    ui.separator();
                    ui.checkbox(&mut self.sout, "Selection outlines");
                    ui.checkbox(&mut self.sfill, "Selection fill");
                    ui.checkbox(&mut self.sgrid, "Selection grid");
                });
                ui.menu_button(format!("{} Export", ic::EXPORT), |ui| {
                    if ui.button(format!("{} Canvas...", ic::EXPORT)).clicked() {
                        self.exp_canvas();
                        ui.close_menu();
                    }
                    if ui.button(format!("{} Selected Texture...", ic::EXPORT)).clicked() {
                        self.exp_layer();
                        ui.close_menu();
                    }
                    if ui.button(format!("{} All Textures...", ic::EXPORT)).clicked() {
                        self.exp_all();
                        ui.close_menu();
                    }
                });
                ui.menu_button(format!("{} Help", ic::HELP), |ui| {
                    if ui.button(format!("{} Help and Shortcuts   F1", ic::HELP)).clicked() {
                        self.help = true;
                        ui.close_menu();
                    }
                    if ui.button(format!("{} Welcome Screen", ic::INFO)).clicked() {
                        self.wel = true;
                        ui.close_menu();
                    }
                    if ui.button(format!("{} About", ic::INFO)).clicked() {
                        self.about = true;
                        ui.close_menu();
                    }
                });
                ui.separator();
                if ui.add_enabled(!self.undo.is_empty(), egui::Button::new(format!("{} Undo", ic::UNDO))).on_hover_text("Undo (Ctrl+Z)").clicked() {
                    self.req = 1;
                }
                if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(format!("{} Redo", ic::REDO))).on_hover_text("Redo (Ctrl+Y or Ctrl+Shift+Z)").clicked() {
                    self.req = 2;
                }
            });
        });
    }

    pub fn help_ui(&mut self, ctx: &Context) {
        let mut op = self.help;
        egui::Window::new("Help").open(&mut op).default_width(480.).default_height(520.).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (t, b) in TOPICS.iter() {
                    egui::CollapsingHeader::new(*t).default_open(false).show(ui, |ui| {
                        ui.label(*b);
                    });
                }
                egui::CollapsingHeader::new("Keyboard shortcuts").default_open(true).show(ui, |ui| {
                    egui::Grid::new("hk").num_columns(2).striped(true).show(ui, |ui| {
                        for (k, a) in KEYS {
                            ui.label(RichText::new(k).color(pal().ac));
                            ui.label(a);
                            ui.end_row();
                        }
                    });
                });
                egui::CollapsingHeader::new("Mouse").default_open(false).show(ui, |ui| {
                    egui::Grid::new("hm").num_columns(2).striped(true).show(ui, |ui| {
                        for (k, a) in MOUSE {
                            ui.label(RichText::new(k).color(pal().ac));
                            ui.label(a);
                            ui.end_row();
                        }
                    });
                });
            });
        });
        self.help = op;
        let mut ab = self.about;
        egui::Window::new("About").open(&mut ab).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(72., 72.), Sense::hover());
                ic::logo(ui.painter(), r);
                ui.vertical(|ui| {
                    ui.heading("UNWRAPMYTEXTURE");
                    ui.label(format!("Version {VER}"));
                    ui.label("Created by Shubhayu15");
                    ui.hyperlink_to("github.com/Shubhayu15", "https://github.com/Shubhayu15");
                });
            });
            ui.separator();
            ui.label("Extract flat, correctly proportioned textures from photographs for 3D models and retro game assets.");
            ui.label("Built with Rust, egui and image.");
        });
        self.about = ab;
    }
}
