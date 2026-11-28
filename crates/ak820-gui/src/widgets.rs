use crate::theme::{ACCENT, BORDER};
use eframe::egui;

pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool, label: &str) -> egui::Response {
    let mut changed = false;
    let resp = ui.horizontal(|ui| {
        let desired = egui::vec2(40.0, 20.0);
        let (rect, r) = ui.allocate_exact_size(desired, egui::Sense::click());
        if r.clicked() {
            *on = !*on;
            changed = true;
        }
        let bg = if *on { ACCENT } else { egui::Color32::from_rgb(56, 56, 64) };
        let radius = rect.height() * 0.5;
        ui.painter().rect_filled(rect, radius, bg);
        ui.painter().rect_stroke(rect, radius, egui::Stroke::new(1.0_f32, if *on { ACCENT } else { BORDER }));
        let knob_x = if *on { rect.max.x - radius } else { rect.min.x + radius };
        ui.painter().circle_filled(egui::pos2(knob_x, rect.center().y), radius - 3.0, egui::Color32::WHITE);
        if !label.is_empty() {
            if ui.add(egui::Label::new(label).sense(egui::Sense::click())).clicked() {
                *on = !*on;
                changed = true;
            }
        }
        r
    });
    let mut r = resp.inner;
    if changed { r.mark_changed(); }
    r
}

pub fn svg_icon(ui: &mut egui::Ui, uri: &'static str, bytes: &'static [u8], size: f32, tint: egui::Color32) {
    ui.add(
        egui::Image::from_bytes(uri, bytes)
            .fit_to_exact_size(egui::vec2(size, size))
            .tint(tint),
    );
}

pub fn led_icon(mode: u8) -> (&'static str, &'static [u8]) {
    match mode {
        1 => ("bytes://m1.svg", include_bytes!("../assets/icons/i_carbon_sun.svg")),
        2 => ("bytes://m2.svg", include_bytes!("../assets/icons/i_carbon_data_enrichment.svg")),
        3 => ("bytes://m3.svg", include_bytes!("../assets/icons/i_carbon_idea.svg")),
        4 => ("bytes://m4.svg", include_bytes!("../assets/icons/i_ion_sparkles_outline.svg")),
        5 => ("bytes://m5.svg", include_bytes!("../assets/icons/i_carbon_snow_heavy.svg")),
        6 => ("bytes://m6.svg", include_bytes!("../assets/icons/i_ion_flower_outline.svg")),
        7 => ("bytes://m7.svg", include_bytes!("../assets/icons/i_carbon_windy.svg")),
        8 => ("bytes://m8.svg", include_bytes!("../assets/icons/i_ion_ios_loop_strong.svg")),
        9 => ("bytes://m9.svg", include_bytes!("../assets/icons/i_carbon_soil_moisture_global.svg")),
        10 => ("bytes://m10.svg", include_bytes!("../assets/icons/i_carbon_chevron_sort.svg")),
        11 => ("bytes://m11.svg", include_bytes!("../assets/icons/i_carbon_binding_02.svg")),
        12 => ("bytes://m12.svg", include_bytes!("../assets/icons/i_carbon_mountain.svg")),
        13 => ("bytes://m13.svg", include_bytes!("../assets/icons/i_carbon_lightning.svg")),
        14 => ("bytes://m14.svg", include_bytes!("../assets/icons/i_carbon_switch_layer_2.svg")),
        15 => ("bytes://m15.svg", include_bytes!("../assets/icons/i_ion_radio_outline.svg")),
        16 => ("bytes://m16.svg", include_bytes!("../assets/icons/i_carbon_smoke.svg")),
        17 => ("bytes://m17.svg", include_bytes!("../assets/icons/i_ion_prism_outline.svg")),
        18 => ("bytes://m18.svg", include_bytes!("../assets/icons/i_ion_rainy_outline.svg")),
        19 => ("bytes://m19.svg", include_bytes!("../assets/icons/i_ion_swap_horizontal_outline.svg")),
        _ => ("bytes://m128.svg", include_bytes!("../assets/icons/i_ion_create_outline.svg")),
    }
}

