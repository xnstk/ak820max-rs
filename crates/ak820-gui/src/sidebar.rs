use crate::state::{Ak820App, NavTab};
use crate::theme::{ACCENT, ACCENT_BG, BG_CARD, BG_PANEL, BORDER};
use eframe::egui;

fn nav_icon(tab: NavTab) -> (&'static str, &'static [u8]) {
    match tab {
        NavTab::CustomKeys => ("bytes://nav_kb.svg", include_bytes!("../assets/icons/i_carbon_keyboard.svg")),
        NavTab::Lighting => ("bytes://nav_led.svg", include_bytes!("../assets/icons/i_carbon_sun.svg")),
        NavTab::Macros => ("bytes://nav_mac.svg", include_bytes!("../assets/icons/i_ion_create_outline.svg")),
        NavTab::Performance => ("bytes://nav_perf.svg", include_bytes!("../assets/icons/i_carbon_lightning.svg")),
        NavTab::AdvancedKeys => ("bytes://nav_adv.svg", include_bytes!("../assets/icons/i_carbon_switch_layer_2.svg")),
        NavTab::Settings => ("bytes://nav_set.svg", include_bytes!("../assets/icons/i_carbon_settings.svg")),
    }
}

impl Ak820App {
    pub fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.set_width(224.0);
            egui::Frame::none()
                .fill(BG_PANEL)
                .rounding(10.0)
                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("AK820MAX").size(16.0).strong().color(egui::Color32::WHITE));
                    ui.horizontal(|ui| {
                        let col = if self.dev.is_some() {
                            egui::Color32::from_rgb(46, 204, 113)
                        } else {
                            egui::Color32::from_rgb(235, 87, 87)
                        };
                        let (ir, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                        egui::Image::from_bytes("bytes://usb.svg", include_bytes!("../assets/icons/i_carbon_usb.svg"))
                            .tint(col)
                            .paint_at(ui, ir);
                        let txt = if self.dev.is_some() { "Проводное соединение" } else { "Отключено" };
                        ui.label(egui::RichText::new(txt).size(12.0).color(col));
                    });
                    if let Some(st) = &self.settings {
                        ui.label(egui::RichText::new(format!("Опрос: {} Hz", st.report_rate_hz())).size(11.0).color(egui::Color32::GRAY));
                    }
                });

            ui.add_space(8.0);
            egui::Frame::none()
                .fill(BG_PANEL)
                .rounding(10.0)
                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    let items = [
                        (NavTab::CustomKeys, "Пользовательские клавиши"),
                        (NavTab::Lighting, "Настройки эффектов света"),
                        (NavTab::Macros, "Команда быстрого доступа"),
                        (NavTab::Performance, "Производительность"),
                        (NavTab::AdvancedKeys, "Расширенные клавиши"),
                        (NavTab::Settings, "Настройки"),
                    ];
                    for (tab, label) in items {
                        let act = self.nav == tab;
                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(204.0, 34.0), egui::Sense::click());
                        let bg = if act { ACCENT_BG } else if resp.hovered() { BG_CARD } else { egui::Color32::TRANSPARENT };
                        let brd = if act { ACCENT } else { egui::Color32::TRANSPARENT };
                        ui.painter().rect_filled(rect, 6.0, bg);
                        ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(1.0_f32, brd));

                        let col = if act { ACCENT } else { egui::Color32::from_rgb(215, 215, 222) };
                        let (uri, bytes) = nav_icon(tab);
                        let ir = egui::Rect::from_min_size(egui::pos2(rect.min.x + 8.0, rect.center().y - 7.5), egui::vec2(15.0, 15.0));
                        egui::Image::from_bytes(uri, bytes).tint(col).paint_at(ui, ir);
                        ui.painter().text(
                            egui::pos2(rect.min.x + 30.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(12.5),
                            col,
                        );
                        if resp.clicked() {
                            self.nav = tab;
                        }
                    }
                });

            ui.add_space(8.0);
            egui::Frame::none()
                .fill(BG_PANEL)
                .rounding(10.0)
                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Файл конфигурации").size(12.0).color(egui::Color32::GRAY));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.new_profile_name).desired_width(156.0).hint_text("Новый профиль"));
                        let plus_btn = egui::Button::new(egui::RichText::new("+").strong().color(ACCENT))
                            .fill(ACCENT_BG)
                            .stroke(egui::Stroke::new(1.0_f32, ACCENT))
                            .min_size(egui::vec2(28.0, 24.0));
                        if ui.add(plus_btn).on_hover_text("Создать профиль").clicked() {
                            let name = if self.new_profile_name.trim().is_empty() {
                                format!("profile_{}", self.profiles.len() + 1)
                            } else {
                                self.new_profile_name.trim().to_string()
                            };
                            self.save_local_profile(&name);
                            self.new_profile_name.clear();
                        }
                    });

                    ui.add_space(6.0);
                    let mut to_delete: Option<String> = None;
                    egui::ScrollArea::vertical().id_salt("prof_scroll").max_height(135.0).show(ui, |ui| {
                        for p in self.profiles.clone() {
                            let act = self.active_profile == p;
                            ui.horizontal(|ui| {
                                let b = egui::Button::new(
                                    egui::RichText::new(&p)
                                        .size(12.5)
                                        .color(if act { ACCENT } else { egui::Color32::LIGHT_GRAY }),
                                )
                                .fill(if act { ACCENT_BG } else { BG_CARD })
                                .stroke(egui::Stroke::new(1.0_f32, if act { ACCENT } else { BORDER }))
                                .min_size(egui::vec2(160.0, 26.0));
                                if ui.add(b).clicked() {
                                    self.active_profile = p.clone();
                                }

                                let (d_rect, d_resp) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                                let d_bg = if d_resp.hovered() {
                                    egui::Color32::from_rgb(75, 25, 30)
                                } else {
                                    BG_CARD
                                };
                                let d_col = if d_resp.hovered() {
                                    egui::Color32::from_rgb(245, 95, 95)
                                } else {
                                    egui::Color32::GRAY
                                };
                                ui.painter().rect_filled(d_rect, 4.0, d_bg);
                                ui.painter().rect_stroke(d_rect, 4.0, egui::Stroke::new(1.0_f32, BORDER));
                                let ir = egui::Rect::from_center_size(d_rect.center(), egui::vec2(14.0, 14.0));
                                egui::Image::from_bytes("bytes://trash.svg", include_bytes!("../assets/icons/trash.svg"))
                                    .tint(d_col)
                                    .paint_at(ui, ir);
                                if d_resp.on_hover_text("Удалить профиль").clicked() {
                                    to_delete = Some(p.clone());
                                }
                            });
                        }
                    });
                    if let Some(name) = to_delete {
                        self.delete_local_profile(&name);
                    }

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let apply_btn = egui::Button::new(egui::RichText::new("Применить").strong().color(egui::Color32::WHITE))
                            .fill(ACCENT)
                            .min_size(egui::vec2(96.0, 28.0));
                        if ui.add(apply_btn).clicked() {
                            let cur = self.active_profile.clone();
                            self.load_local_profile(&cur);
                        }
                        if ui.add(egui::Button::new("Сохранить").min_size(egui::vec2(92.0, 28.0))).clicked() {
                            let cur = self.active_profile.clone();
                            self.save_local_profile(&cur);
                        }
                    });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("Импорт...").min_size(egui::vec2(76.0, 26.0))).clicked() {
                            self.open_import_dialog(ui.ctx().clone());
                        }
                        if ui.add(egui::Button::new("Скачать / Экспорт...").min_size(egui::vec2(112.0, 26.0))).clicked() {
                            self.show_export_modal = true;
                        }
                    });
                });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                let fw = self.info.as_ref().map(|i| i.fw_version.as_str()).unwrap_or("1.11");
                ui.label(egui::RichText::new(format!("AK820MAX v{fw}")).size(11.0).color(egui::Color32::GRAY));
                ui.horizontal(|ui| {
                    if ui.button("Обновить").clicked() { self.refresh_all(); }
                    if ui.button("Переподкл.").clicked() { self.reconnect(); }
                });
            });
        });
    }
}

