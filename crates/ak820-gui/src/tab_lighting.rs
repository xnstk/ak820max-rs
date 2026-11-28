use crate::state::Ak820App;
use crate::theme::{ACCENT, ACCENT_BG, BG_CARD, BG_PANEL, BORDER};
use crate::widgets::{led_icon, svg_icon, toggle_switch};
use ak820_proto::{KEY_LAYOUT, SITE_LED_MODES};
use eframe::egui;
use std::f32::consts::TAU;

fn draw_color_wheel(ui: &mut egui::Ui, rgb: &mut [u8; 3]) -> bool {
    let mut hsva = egui::ecolor::Hsva::from_srgb(*rgb);
    let size = 148.0_f32;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click_and_drag());
    let center = rect.center();
    let radius = size * 0.48;

    let mut mesh = egui::Mesh::default();
    let segs = 64u32;
    mesh.colored_vertex(center, egui::Color32::from(egui::ecolor::Hsva::new(0.0, 0.0, hsva.v.max(0.15), 1.0)));
    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * TAU;
        let pos = center + egui::vec2(ang.cos(), ang.sin()) * radius;
        let col = egui::Color32::from(egui::ecolor::Hsva::new(i as f32 / segs as f32, 1.0, hsva.v.max(0.15), 1.0));
        mesh.colored_vertex(pos, col);
    }
    for i in 1..=segs {
        mesh.add_triangle(0, i, i + 1);
    }
    ui.painter().add(egui::Shape::mesh(mesh));

    let cur_ang = hsva.h * TAU;
    let cur_pos = center + egui::vec2(cur_ang.cos(), cur_ang.sin()) * (hsva.s * radius);
    ui.painter().circle_stroke(cur_pos, 5.0, egui::Stroke::new(2.0_f32, egui::Color32::WHITE));
    ui.painter().circle_stroke(cur_pos, 6.0, egui::Stroke::new(1.0_f32, egui::Color32::BLACK));

    let mut changed = false;
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let d = pos - center;
            hsva.h = (d.y.atan2(d.x).rem_euclid(TAU)) / TAU;
            hsva.s = (d.length() / radius).clamp(0.0, 1.0);
            if hsva.v < 0.05 { hsva.v = 1.0; }
            *rgb = hsva.to_srgb();
            changed = true;
        }
    }
    ui.add_space(4.0);
    if ui.add(egui::Slider::new(&mut hsva.v, 0.0..=1.0).text("V")).changed() {
        *rgb = hsva.to_srgb();
        changed = true;
    }
    changed
}

impl Ak820App {
    pub fn ui_lighting(&mut self, ui: &mut egui::Ui) {
        let Some(mut led) = self.led.clone() else { return };
        let mut changed = false;
        let mut paint_action: Option<bool> = None;

        ui.horizontal_top(|ui| {
            // Левая часть (~46%): 2 просторные колонки карточек с SVG-иконками
            let left_w = ((ui.available_width() * 0.46) as f32).clamp(320.0, 480.0);
            ui.vertical(|ui| {
                ui.set_width(left_w);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Эффекты освещения").strong());
                    ui.add_space(8.0);
                    let mut on = led.brightness > 0;
                    if toggle_switch(ui, &mut on, "").changed() {
                        led.brightness = if on { 6 } else { 0 };
                        changed = true;
                    }
                });
                ui.add_space(6.0);
                let tile_w = ((left_w - 14.0) / 2.0).floor();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for m in SITE_LED_MODES {
                        let act = led.mode == m.id;
                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(tile_w, 34.0), egui::Sense::click());
                        let bg = if act { ACCENT_BG } else { BG_CARD };
                        let brd = if act || resp.hovered() { ACCENT } else { BORDER };
                        ui.painter().rect_filled(rect, 6.0, bg);
                        ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(1.0_f32, brd));

                        let (uri, bytes) = led_icon(m.id);
                        let icon_rect = egui::Rect::from_min_size(egui::pos2(rect.min.x + 8.0, rect.center().y - 8.0), egui::vec2(16.0, 16.0));
                        let tint = if act { ACCENT } else { egui::Color32::LIGHT_GRAY };
                        egui::Image::from_bytes(uri, bytes).tint(tint).paint_at(ui, icon_rect);

                        let text_rect = egui::Rect::from_min_max(egui::pos2(rect.min.x + 30.0, rect.min.y + 2.0), egui::pos2(rect.max.x - 6.0, rect.max.y - 2.0));
                        ui.painter().with_clip_rect(text_rect).text(
                            egui::pos2(text_rect.min.x, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            m.name,
                            egui::FontId::proportional(11.5),
                            if act { ACCENT } else { egui::Color32::from_rgb(225, 225, 232) },
                        );
                        if resp.on_hover_text(m.name).clicked() {
                            led.mode = m.id;
                            changed = true;
                        }
                    }
                });
            });

            ui.add_space(12.0);

            // Центр: параметры света (1..5 максимум для AK820MAX)
            ui.vertical(|ui| {
                ui.set_width(220.0);
                ui.label(egui::RichText::new("Редактирование света").strong());
                ui.add_space(6.0);
                egui::Frame::none().fill(BG_PANEL).rounding(8.0).stroke(egui::Stroke::new(1.0_f32, BORDER)).inner_margin(10.0).show(ui, |ui| {
                    ui.label("Цветовой режим");
                    ui.horizontal(|ui| {
                        changed |= ui.radio_value(&mut led.color_mode, 0, "Монохром").changed();
                        changed |= ui.radio_value(&mut led.color_mode, 1, "RGB").changed();
                    });
                });
                ui.add_space(6.0);
                egui::Frame::none().fill(BG_PANEL).rounding(8.0).stroke(egui::Stroke::new(1.0_f32, BORDER)).inner_margin(10.0).show(ui, |ui| {
                    changed |= ui.add(egui::Slider::new(&mut led.brightness, 0..=6).text("Яркость")).changed();
                    changed |= ui.add(egui::Slider::new(&mut led.speed, 1..=6).text("Скорость")).changed();
                    changed |= ui.add(egui::Slider::new(&mut led.direction, 0..=3).text("Направл.")).changed();
                });
                if led.mode == 128 {
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new("Закрасить выбранные").fill(ACCENT).min_size(egui::vec2(200.0, 30.0))).clicked() {
                        paint_action = Some(false);
                    }
                    if ui.add(egui::Button::new("Закрасить все клавиши").min_size(egui::vec2(200.0, 28.0))).clicked() {
                        paint_action = Some(true);
                    }
                }
            });

            ui.add_space(12.0);

            // Правая часть: Колесо и HEX/RGB
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Цветовые настройки").strong());
                ui.add_space(6.0);
                let mut rgb = if led.mode == 128 { self.paint_rgb } else { [led.red, led.green, led.blue] };
                let mut apply_rgb = false;

                ui.horizontal(|ui| {
                    ui.label("HEX:");
                    if ui.add(egui::TextEdit::singleline(&mut self.hex_input).desired_width(78.0)).changed() {
                        let h = self.hex_input.trim().trim_start_matches("#");
                        if h.len() == 6 {
                            if let (Ok(r), Ok(g), Ok(b)) = (
                                u8::from_str_radix(&h[0..2], 16),
                                u8::from_str_radix(&h[2..4], 16),
                                u8::from_str_radix(&h[4..6], 16),
                            ) {
                                rgb = [r, g, b];
                                apply_rgb = true;
                            }
                        }
                    }
                    let (swatch, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                    ui.painter().rect_filled(swatch, 4.0, egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                });
                ui.horizontal(|ui| {
                    let mut c_ch = false;
                    c_ch |= ui.add(egui::DragValue::new(&mut rgb[0]).prefix("R:")).changed();
                    c_ch |= ui.add(egui::DragValue::new(&mut rgb[1]).prefix("G:")).changed();
                    c_ch |= ui.add(egui::DragValue::new(&mut rgb[2]).prefix("B:")).changed();
                    if c_ch {
                        self.hex_input = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                        apply_rgb = true;
                    }
                });
                ui.add_space(4.0);
                if draw_color_wheel(ui, &mut rgb) {
                    self.hex_input = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                    apply_rgb = true;
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for preset in [[0,0,0], [0,64,255], [0,255,255], [0,255,64], [255,255,0], [255,0,0], [255,0,255], [255,255,255]] {
                        let (rect, r) = ui.allocate_exact_size(egui::vec2(19.0, 19.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, 3.0, egui::Color32::from_rgb(preset[0], preset[1], preset[2]));
                        ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0_f32, BORDER));
                        if r.clicked() {
                            rgb = preset;
                            self.hex_input = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                            apply_rgb = true;
                        }
                    }
                });
                if apply_rgb {
                    if led.mode == 128 {
                        self.paint_rgb = rgb;
                    } else {
                        led.red = rgb[0];
                        led.green = rgb[1];
                        led.blue = rgb[2];
                        led.color_mode = 0;
                        changed = true;
                    }
                }
            });
        });

        let _ = svg_icon;
        self.led = Some(led.clone());
        if changed {
            self.write_led_effect(&led);
        }
        if let Some(all) = paint_action {
            if all {
                for k in KEY_LAYOUT { self.custom_leds[k.slot as usize] = self.paint_rgb; }
            } else {
                for &s in &self.selected { self.custom_leds[s as usize] = self.paint_rgb; }
            }
            self.write_custom_led();
        }
    }
}

