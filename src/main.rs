#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]
mod adj;
mod app;
mod canvas;
mod comp;
mod eraser;
mod extract;
mod geom;
mod help;
mod icons;
mod model;
mod panels;
mod srcview;
mod theme;
mod welcome;

fn fail(m: &str) {
    let p = std::env::temp_dir().join("unwrapmytexture.log");
    let _ = std::fs::write(&p, m);
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("UNWRAPMYTEXTURE error")
        .set_description(format!("{m}\n\nLog: {}", p.display()))
        .show();
}

fn icon() -> Option<eframe::egui::IconData> {
    let im = image::load_from_memory(include_bytes!("../assets/icon.png")).ok()?.to_rgba8();
    let (width, height) = im.dimensions();
    Some(eframe::egui::IconData { rgba: im.into_raw(), width, height })
}

fn main() -> eframe::Result<()> {
    std::panic::set_hook(Box::new(|i| fail(&i.to_string())));
    let mut vp = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1500.0, 900.0])
        .with_title("UNWRAPMYTEXTURE v1.05")
        .with_drag_and_drop(true);
    if let Some(i) = icon() {
        vp = vp.with_icon(i);
    }
    let o = eframe::NativeOptions { viewport: vp, ..Default::default() };
    let r = eframe::run_native("UNWRAPMYTEXTURE", o, Box::new(|cc| Ok(Box::new(app::App::new(cc)))));
    if let Err(e) = &r {
        fail(&e.to_string());
    }
    r
}
