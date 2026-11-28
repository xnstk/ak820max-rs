use eframe::egui;
use std::fs;

pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(255, 106, 0);
pub const ACCENT_BG: egui::Color32 = egui::Color32::from_rgb(42, 22, 8);
pub const BG_ROOT: egui::Color32 = egui::Color32::from_rgb(13, 13, 15);
pub const BG_PANEL: egui::Color32 = egui::Color32::from_rgb(20, 20, 23);
pub const BG_CARD: egui::Color32 = egui::Color32::from_rgb(28, 28, 32);
pub const KB_FRAME: egui::Color32 = egui::Color32::from_rgb(46, 30, 20);
pub const BORDER: egui::Color32 = egui::Color32::from_rgb(48, 48, 54);

pub fn load_cyrillic_font(ctx: &egui::Context) {
    let mut candidates = vec![
        "/usr/share/fonts/noto/NotoSans-Regular.ttf".to_string(),
        "/usr/share/fonts/TTF/DejaVuSans.ttf".to_string(),
        "/usr/share/fonts/TTF/OpenSans-Regular.ttf".to_string(),
        "/usr/share/fonts/noto/NotoSerif-Regular.ttf".to_string(),
    ];
    if let Ok(out) = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", "sans:lang=ru"])
        .output()
    {
        let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !p.is_empty() {
            candidates.insert(0, p);
        }
    }
    let mut fonts = egui::FontDefinitions::default();
    let mut loaded = false;
    for (idx, path) in candidates.iter().enumerate() {
        if let Ok(bytes) = fs::read(path) {
            let id = format!("sys_font_{idx}");
            fonts.font_data.insert(id.clone(), egui::FontData::from_owned(bytes));
            if let Some(vec) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                vec.insert(if loaded { 1 } else { 0 }, id.clone());
            }
            if let Some(vec) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                vec.push(id);
            }
            loaded = true;
        }
    }
    if loaded {
        ctx.set_fonts(fonts);
    }
}

pub fn apply_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let mut vis = egui::Visuals::dark();
    vis.panel_fill = BG_ROOT;
    vis.window_fill = BG_PANEL;
    vis.extreme_bg_color = BG_CARD;
    vis.widgets.inactive.bg_fill = BG_CARD;
    vis.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
    vis.widgets.hovered.bg_fill = egui::Color32::from_rgb(38, 38, 44);
    vis.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT);
    vis.widgets.active.bg_fill = ACCENT_BG;
    vis.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, ACCENT);
    vis.selection.bg_fill = ACCENT;
    vis.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
    style.visuals = vis;
    ctx.set_style(style);
}

