mod keyboard;
mod sidebar;
mod state;
mod tab_keys;
mod tab_lighting;
mod tab_perf;
mod theme;
mod widgets;

use ak820_proto::KeyAction;
use eframe::egui;
use state::{Ak820App, DialogEvent, NavTab};
use theme::{ACCENT, ACCENT_BG, BG_CARD, BG_PANEL, BORDER};

impl eframe::App for Ak820App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut pending_dlg = Vec::new();
        if let Some(rx) = &self.dialog_rx {
            while let Ok(ev) = rx.try_recv() {
                pending_dlg.push(ev);
            }
        }
        for ev in pending_dlg {
            match ev {
                DialogEvent::Import(path) => self.import_profile_file(&path),
                DialogEvent::ExportConf(path) => self.export_conf_file(&path),
                DialogEvent::ExportJson(path) => self.export_json_file(&path),
            }
        }

        if let Some(rx) = &self.live_rx {
            while let Ok(batch) = rx.try_recv() {
                for st in batch {
                    self.live_map.insert(st.slot, st);
                }
            }
        }

        if self.show_export_modal {
            let mut action = 0u8; // 1 = conf, 2 = json, 3 = cancel
            egui::Window::new("Выбор формата экспорта")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .fixed_size(egui::vec2(560.0, 260.0))
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new("Выберите формат сохранения конфигурации:").size(13.0).color(egui::Color32::LIGHT_GRAY));
                    ui.add_space(10.0);
                    ui.columns(2, |cols| {
                        egui::Frame::none()
                            .fill(ACCENT_BG)
                            .rounding(8.0)
                            .stroke(egui::Stroke::new(1.5_f32, ACCENT))
                            .inner_margin(12.0)
                            .show(&mut cols[0], |ui| {
                                ui.set_min_height(155.0);
                                ui.label(egui::RichText::new("Нативный формат (.conf)").size(14.5).strong().color(ACCENT));
                                ui.add_space(6.0);
                                ui.label(egui::RichText::new("Скомпилированный бинарник готовых 64-байтных HID-пакетов.").size(11.5));
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new("• Применяется у нас сразу без прослойки\n• Точно сохраняет цвета (в т.ч. монохром), RT и бинды\n• Поддерживается в ak820-gui и ak820ctl").size(11.0).color(egui::Color32::LIGHT_GRAY));
                                ui.add_space(10.0);
                                if ui.add(egui::Button::new(egui::RichText::new("Скачать .conf...").strong().color(egui::Color32::WHITE)).fill(ACCENT).min_size(egui::vec2(230.0, 30.0))).clicked() {
                                    action = 1;
                                }
                            });

                        egui::Frame::none()
                            .fill(BG_PANEL)
                            .rounding(8.0)
                            .stroke(egui::Stroke::new(1.0_f32, BORDER))
                            .inner_margin(12.0)
                            .show(&mut cols[1], |ui| {
                                ui.set_min_height(155.0);
                                ui.label(egui::RichText::new("Стандартный формат (.json)").size(14.5).strong().color(egui::Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(egui::RichText::new("Официальный JSON-формат веб-драйвера AJAZZ.").size(11.5));
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new("• Обратная совместимость с оригинальным сайтом\n• У нас загружается через прослойку-компилятор\n• Обычный текстовый файл (можно править вручную)").size(11.0).color(egui::Color32::LIGHT_GRAY));
                                ui.add_space(10.0);
                                if ui.add(egui::Button::new("Скачать .json...").fill(BG_CARD).min_size(egui::vec2(230.0, 30.0))).clicked() {
                                    action = 2;
                                }
                            });
                    });
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Отмена").clicked() {
                            action = 3;
                        }
                    });
                });
            match action {
                1 => {
                    self.show_export_modal = false;
                    self.open_export_conf_dialog(ctx.clone());
                }
                2 => {
                    self.show_export_modal = false;
                    self.open_export_json_dialog(ctx.clone());
                }
                3 => self.show_export_modal = false,
                _ => {}
            }
        }

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.status_msg).size(11.5).color(egui::Color32::GRAY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("Выбрано клавиш: {}", self.selected.len())).size(11.5).color(ACCENT));
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                self.draw_sidebar(ui);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    if self.nav != NavTab::Settings {
                        ui.horizontal_top(|ui| {
                            self.draw_keyboard(ui);
                            if self.nav == NavTab::CustomKeys {
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    let b1 = egui::Button::new("Обычный")
                                        .fill(if !self.edit_fn_layer { ACCENT } else { BG_CARD })
                                        .min_size(egui::vec2(95.0, 28.0));
                                    let b2 = egui::Button::new("Fn")
                                        .fill(if self.edit_fn_layer { ACCENT } else { BG_CARD })
                                        .min_size(egui::vec2(95.0, 28.0));
                                    if ui.add(b1).clicked() { self.edit_fn_layer = false; }
                                    if ui.add(b2).clicked() { self.edit_fn_layer = true; }
                                    ui.add_space(6.0);
                                    if ui.button("Сбросить").clicked() {
                                        if let Some(&slot) = self.selected.iter().next() {
                                            self.bind_key_action(slot, KeyAction::default());
                                        }
                                    }
                                });
                            }
                        });
                        ui.add_space(10.0);
                    }

                    egui::ScrollArea::vertical().show(ui, |ui| match self.nav {
                        NavTab::CustomKeys => self.ui_custom_keys(ui),
                        NavTab::Lighting => self.ui_lighting(ui),
                        NavTab::Macros => self.ui_macros(ui),
                        NavTab::Performance => self.ui_performance(ui, ctx),
                        NavTab::AdvancedKeys => self.ui_advanced(ui),
                        NavTab::Settings => self.ui_settings(ui),
                    });
                });
            });
        });
    }
}

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/icon_128.png")).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

fn main() -> eframe::Result<()> {
    let mut vp = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([1024.0, 680.0])
        .with_app_id("ak820-gui");
    if let Some(icon) = load_window_icon() {
        vp = vp.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport: vp,
        ..Default::default()
    };
    eframe::run_native(
        "AJAZZ AK820MAX",
        options,
        Box::new(|cc| Ok(Box::new(Ak820App::new(cc)))),
    )
}

