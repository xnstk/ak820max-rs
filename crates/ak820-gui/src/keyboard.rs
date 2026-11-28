use crate::state::{Ak820App, NavTab};
use crate::theme::{ACCENT, KB_FRAME};
use ak820_proto::KEY_LAYOUT;
use eframe::egui;
use std::sync::atomic::Ordering;

impl Ak820App {
    pub fn draw_keyboard(&mut self, ui: &mut egui::Ui) {
        let reserve = if self.nav == NavTab::CustomKeys { 125.0 } else { 16.0 };
        let avail_w = (ui.available_width() - reserve).max(580.0);
        let unit = ((avail_w - 24.0) / 16.8).clamp(28.0, 44.0);
        let key_h = unit * 0.92;
        let gap = 4.0_f32;
        let is_live = self.live_enabled.load(Ordering::Relaxed);
        let is_perf = self.nav == NavTab::Performance;
        let is_custom_led = self.nav == NavTab::Lighting && self.led.as_ref().is_some_and(|l| l.mode == 128);
        let multi = ui.input(|i| i.modifiers.ctrl || i.modifiers.shift);

        egui::Frame::none()
            .fill(KB_FRAME)
            .rounding(10.0)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    for row in 0..6u8 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
                            for k in KEY_LAYOUT.iter().filter(|k| k.row == row) {
                                if k.gap_u > 0.0 {
                                    ui.add_space(k.gap_u * unit);
                                }
                                let w = k.width_u * unit + (k.width_u - 1.0).max(0.0) * gap;
                                let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, key_h), egui::Sense::click());
                                let sel = self.selected.contains(&k.slot);

                                let mut bg = if is_perf {
                                    if sel { egui::Color32::from_rgb(190, 96, 26) } else { egui::Color32::from_rgb(138, 86, 40) }
                                } else if sel {
                                    egui::Color32::from_rgb(76, 42, 18)
                                } else {
                                    egui::Color32::from_rgb(44, 34, 28)
                                };

                                if is_custom_led {
                                    if let Some(c) = self.custom_leds.get(k.slot as usize) {
                                        bg = egui::Color32::from_rgb(c[0], c[1], c[2]);
                                    }
                                }

                                let p = ui.painter();
                                p.rect_filled(rect, 5.0, bg);

                                if is_live {
                                    if let Some(st) = self.live_map.get(&k.slot) {
                                        let frac = (st.stroke_raw as f32 / 330.0).clamp(0.0, 1.0);
                                        if frac > 0.01 {
                                            let fr = egui::Rect::from_min_max(
                                                egui::pos2(rect.min.x, rect.max.y - rect.height() * frac),
                                                rect.max,
                                            );
                                            p.rect_filled(fr, 4.0, egui::Color32::from_rgba_unmultiplied(255, 110, 0, 175));
                                        }
                                    }
                                }

                                let stroke = if sel {
                                    egui::Stroke::new(2.0_f32, ACCENT)
                                } else if resp.hovered() {
                                    egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(220, 150, 90))
                                } else {
                                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(82, 62, 50))
                                };
                                p.rect_stroke(rect, 5.0, stroke);

                                let fg = if is_custom_led && (bg.r() as u16 + bg.g() as u16 + bg.b() as u16) > 450 {
                                    egui::Color32::BLACK
                                } else {
                                    egui::Color32::from_rgb(245, 240, 235)
                                };

                                if is_perf {
                                    if let Some(t) = self.triggers.get(k.slot as usize) {
                                        p.text(egui::pos2(rect.min.x + 3.0, rect.min.y + 2.0), egui::Align2::LEFT_TOP, format!("{:.2}", t.actuation_mm), egui::FontId::proportional(8.5), fg);
                                        p.text(rect.center(), egui::Align2::CENTER_CENTER, k.name, egui::FontId::proportional(11.0), fg);
                                        if t.rapid_trigger {
                                            p.text(egui::pos2(rect.min.x + 3.0, rect.max.y - 2.0), egui::Align2::LEFT_BOTTOM, format!("{:.2}", t.press_rt_mm), egui::FontId::proportional(8.0), fg);
                                            p.text(egui::pos2(rect.max.x - 3.0, rect.max.y - 2.0), egui::Align2::RIGHT_BOTTOM, format!("{:.2}", t.release_rt_mm), egui::FontId::proportional(8.0), fg);
                                        }
                                    }
                                } else {
                                    p.text(egui::pos2(rect.center().x, rect.center().y - 4.0), egui::Align2::CENTER_CENTER, k.name, egui::FontId::proportional(10.5), fg);
                                    if self.nav == NavTab::CustomKeys || self.nav == NavTab::AdvancedKeys {
                                        let map = if self.edit_fn_layer && self.nav == NavTab::CustomKeys { &self.fn_keys } else { &self.main_keys };
                                        if let Some(a) = map.get(k.slot as usize) {
                                            let is_def = a.page_type == 0 || (a.page_type == 2 && a.p2 == k.hid && !self.edit_fn_layer);
                                            if !is_def {
                                                p.text(egui::pos2(rect.center().x, rect.max.y - 7.0), egui::Align2::CENTER_CENTER, a.describe(), egui::FontId::proportional(8.5), ACCENT);
                                            }
                                        }
                                    }
                                }

                                if resp.clicked() {
                                    if multi {
                                        if !self.selected.insert(k.slot) { self.selected.remove(&k.slot); }
                                    } else {
                                        self.selected.clear();
                                        self.selected.insert(k.slot);
                                    }
                                    self.sync_editors_from_selection();
                                }
                            }
                        });
                    }
                });
            });
    }
}

