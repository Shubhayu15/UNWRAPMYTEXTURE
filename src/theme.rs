use eframe::egui::{vec2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Rounding, Stroke, TextStyle, Visuals};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

static TH: AtomicU8 = AtomicU8::new(0);

pub const VER: &str = "1.05";
pub const NAMES: [&str; 3] = ["Vintage Beige / Neon Purple", "Retro Grey / Neon Orange", "Classic Forest Green"];
pub const PAL: [Color32; 8] = [
    Color32::from_rgb(190, 220, 127),
    Color32::from_rgb(0, 220, 200),
    Color32::from_rgb(255, 176, 0),
    Color32::from_rgb(255, 100, 120),
    Color32::from_rgb(130, 160, 255),
    Color32::from_rgb(255, 130, 40),
    Color32::from_rgb(220, 120, 255),
    Color32::from_rgb(240, 240, 90),
];

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Color32,
    pub pn: Color32,
    pub sf: Color32,
    pub ln: Color32,
    pub bt: Color32,
    pub bd: Color32,
    pub bh: Color32,
    pub bf: Color32,
    pub sl: Color32,
    pub ac: Color32,
    pub tx: Color32,
    pub td: Color32,
    pub ip: Color32,
    pub dark: bool,
}

const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const A: Pal = Pal {
    bg: c(170, 154, 118),
    pn: c(224, 212, 178),
    sf: c(206, 192, 156),
    ln: c(122, 100, 78),
    bt: c(182, 104, 255),
    bd: c(122, 100, 78),
    bh: c(204, 142, 255),
    bf: c(40, 36, 32),
    sl: c(140, 40, 240),
    ac: c(150, 40, 255),
    tx: c(40, 36, 32),
    td: c(252, 248, 255),
    ip: c(244, 238, 216),
    dark: false,
};

const B: Pal = Pal {
    bg: c(60, 63, 67),
    pn: c(88, 92, 97),
    sf: c(52, 54, 57),
    ln: c(30, 32, 34),
    bt: c(52, 54, 57),
    bd: c(255, 124, 32),
    bh: c(84, 74, 66),
    bf: c(238, 238, 232),
    sl: c(255, 112, 16),
    ac: c(255, 128, 30),
    tx: c(238, 238, 232),
    td: c(16, 16, 16),
    ip: c(34, 36, 38),
    dark: true,
};

const F: Pal = Pal {
    bg: c(4, 12, 6),
    pn: c(17, 35, 24),
    sf: c(30, 58, 41),
    ln: c(48, 93, 66),
    bt: c(77, 128, 97),
    bd: c(48, 93, 66),
    bh: c(98, 150, 118),
    bf: c(238, 255, 204),
    sl: c(137, 162, 87),
    ac: c(190, 220, 127),
    tx: c(238, 255, 204),
    td: c(4, 12, 6),
    ip: c(4, 12, 6),
    dark: true,
};

pub fn pal() -> Pal {
    match TH.load(Ordering::Relaxed) {
        1 => B,
        2 => F,
        _ => A,
    }
}

pub fn set_th(i: u8) {
    TH.store(i.min(2), Ordering::Relaxed);
}

fn path() -> PathBuf {
    let b = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    b.join("unwrapmytexture").join("settings.txt")
}

pub fn load_cfg() -> (u8, bool) {
    let t = std::fs::read_to_string(path()).unwrap_or_default();
    let mut r = (0u8, true);
    for l in t.lines() {
        if let Some((k, v)) = l.split_once('=') {
            match k.trim() {
                "theme" => {
                    if let Ok(n) = v.trim().parse::<u8>() {
                        r.0 = n.min(2);
                    }
                }
                "welcome" => r.1 = v.trim() != "0",
                _ => {}
            }
        }
    }
    r
}

pub fn save_cfg(th: u8, w: bool) {
    let p = path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, format!("theme={th}\nwelcome={}\n", w as u8));
}

pub fn fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    f.font_data.insert("px".to_owned(), FontData::from_static(include_bytes!("../assets/pixel.ttf")).into());
    for fam in [FontFamily::Proportional, FontFamily::Monospace] {
        f.families.entry(fam).or_default().insert(0, "px".to_owned());
    }
    ctx.set_fonts(f);
    ctx.style_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, FontId::new(24., FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(16., FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(16., FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(16., FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(16., FontFamily::Monospace)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8., 6.);
        s.spacing.button_padding = vec2(8., 3.);
        s.spacing.interact_size.y = 24.;
    });
}

pub fn visuals(ctx: &Context) {
    let p = pal();
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    let s = |c: Color32| Stroke::new(1.0f32, c);
    v.panel_fill = p.pn;
    v.window_fill = p.pn;
    v.extreme_bg_color = p.ip;
    v.faint_bg_color = p.sf;
    v.window_stroke = s(p.ln);
    v.hyperlink_color = p.ac;
    v.selection.bg_fill = p.sl;
    v.selection.stroke = s(p.td);
    v.widgets.noninteractive.bg_fill = p.pn;
    v.widgets.noninteractive.weak_bg_fill = p.pn;
    v.widgets.noninteractive.bg_stroke = s(p.ln);
    v.widgets.noninteractive.fg_stroke = s(p.tx);
    v.widgets.inactive.bg_fill = p.sf;
    v.widgets.inactive.weak_bg_fill = p.bt;
    v.widgets.inactive.bg_stroke = s(p.bd);
    v.widgets.inactive.fg_stroke = s(p.tx);
    v.widgets.hovered.bg_fill = p.bh;
    v.widgets.hovered.weak_bg_fill = p.bh;
    v.widgets.hovered.bg_stroke = s(p.ac);
    v.widgets.hovered.fg_stroke = s(p.bf);
    v.widgets.active.bg_fill = p.ac;
    v.widgets.active.weak_bg_fill = p.ac;
    v.widgets.active.bg_stroke = s(p.tx);
    v.widgets.active.fg_stroke = s(p.td);
    v.widgets.open.bg_fill = p.sf;
    v.widgets.open.weak_bg_fill = p.sf;
    v.widgets.open.bg_stroke = s(p.ln);
    v.widgets.open.fg_stroke = s(p.tx);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = Rounding::ZERO;
    }
    v.window_rounding = Rounding::ZERO;
    ctx.set_visuals(v);
}
