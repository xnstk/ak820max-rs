use crate::state::{Ak820App, PerfSubTab};
use crate::theme::ACCENT;
use crate::widgets::toggle_switch;
use ak820_proto::{
    hid_name, KeyAction, MacroAction, MacroEntry, ResetType, BASIC_PALETTE, KEY_LAYOUT,
};
use eframe::egui;
use std::sync::atomic::Ordering;

impl Ak820App {
    pub fn ui_macros(&mut self, ui: &mut egui::Ui) {
        let mut pending_bind: Option<(u8, KeyAction)> = None;
        let mut pending_save = false;
        let target_slot = self.selected.iter().next().copied();

        ui.columns(3, |cols| {
            cols[0].label(egui::RichText::new("Список записей ввода").strong());
            cols[0].add_space(4.0);
            for (i, m) in self.macros.iter().enumerate() {
                if cols[0].selectable_label(self.sel_macro_idx == i, format!("{} ({} действ.)", m.name, m.actions.len())).clicked() {
                    self.sel_macro_idx = i;
                }
            }
            cols[0].add_space(8.0);
            cols[0].horizontal(|ui| {
                if ui.add(egui::Button::new("Создать").fill(ACCENT)).clicked() {
                    let next_id = (0..100u8).find(|id| !self.macros.iter().any(|m| m.macro_id == *id)).unwrap_or(0);
                    self.macros.push(MacroEntry { macro_id: next_id, name: format!("Макрос {}", next_id + 1), actions: Vec::new() });
                    self.sel_macro_idx = self.macros.len() - 1;
                }
                if ui.button("Удалить").clicked() && !self.macros.is_empty() {
                    self.macros.remove(self.sel_macro_idx.min(self.macros.len() - 1));
                    self.sel_macro_idx = 0;
                }
            });

            cols[1].label(egui::RichText::new("Редактирование действия").strong());
            cols[1].add_space(4.0);
            cols[1].horizontal(|ui| {
                ui.radio_value(&mut self.macro_is_mouse, false, "Клавиатура");
                ui.radio_value(&mut self.macro_is_mouse, true, "Мышь");
            });
            let sel_name = if self.macro_is_mouse {
                ["ЛКМ (1)", "ПКМ (2)", "СКМ (4)"][self.macro_key_idx.min(2)]
            } else {
                BASIC_PALETTE.get(self.macro_key_idx).map(|x| x.0).unwrap_or("A")
            };
            egui::ComboBox::from_id_salt("mac_key").selected_text(sel_name).show_ui(&mut cols[1], |ui| {
                if self.macro_is_mouse {
                    ui.selectable_value(&mut self.macro_key_idx, 0, "ЛКМ (1)");
                    ui.selectable_value(&mut self.macro_key_idx, 1, "ПКМ (2)");
                    ui.selectable_value(&mut self.macro_key_idx, 2, "СКМ (4)");
                } else {
                    for (idx, (nm, _)) in BASIC_PALETTE.iter().enumerate() {
                        ui.selectable_value(&mut self.macro_key_idx, idx, *nm);
                    }
                }
            });
            cols[1].add(egui::Slider::new(&mut self.macro_delay, 1..=2000).text("Задержка (мс)"));
            cols[1].horizontal(|ui| {
                let code: u8 = if self.macro_is_mouse {
                    [1, 2, 4][self.macro_key_idx.min(2)]
                } else {
                    BASIC_PALETTE.get(self.macro_key_idx).map(|x| x.1).unwrap_or(4)
                };
                let atype: u8 = if self.macro_is_mouse { 1 } else { 3 };
                if ui.button("+ Нажатие и отпуск").clicked() {
                    if let Some(m) = self.macros.get_mut(self.sel_macro_idx) {
                        m.actions.push(MacroAction { is_press: true, action_type: atype, key_code: code, delay_ms: self.macro_delay });
                        m.actions.push(MacroAction { is_press: false, action_type: atype, key_code: code, delay_ms: self.macro_delay });
                    }
                }
                if ui.button("Привязать к клавише").clicked() {
                    if let (Some(slot), Some(m)) = (target_slot, self.macros.get(self.sel_macro_idx)) {
                        pending_bind = Some((slot, KeyAction { page_type: 6, p1: m.macro_id, p2: 0, p3: 1 }));
                    }
                }
            });

            cols[2].label(egui::RichText::new("Список записанных действий").strong());
            cols[2].add_space(4.0);
            if let Some(m) = self.macros.get_mut(self.sel_macro_idx) {
                let mut del_idx = None;
                for (i, a) in m.actions.iter().enumerate() {
                    cols[2].horizontal(|ui| {
                        let nm = if a.action_type == 3 { hid_name(a.key_code) } else { format!("Мышь({})", a.key_code) };
                        let st = if a.is_press { "Нажатие" } else { "Отпуск" };
                        ui.label(format!("{nm} | {st} | {} мс", a.delay_ms));
                        if ui.small_button("X").clicked() { del_idx = Some(i); }
                    });
                }
                if let Some(idx) = del_idx { m.actions.remove(idx); }
            }
            cols[2].add_space(6.0);
            if cols[2].add(egui::Button::new("Сохранить макросы в клавиатуру").fill(ACCENT)).clicked() {
                pending_save = true;
            }
        });

        if pending_save {
            let res = {
                let Some(dev) = self.dev.clone() else { return };
                let Ok(mut d) = dev.lock() else { return };
                d.set_macros(&self.macros)
            };
            match res {
                Ok(()) => self.status_msg = "Макросы записаны в клавиатуру.".into(),
                Err(e) => self.status_msg = format!("Ошибка макросов: {e}"),
            }
        }
        if let Some((slot, act)) = pending_bind {
            self.bind_key_action(slot, act);
        }
    }

    pub fn ui_performance(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            for (t, lbl) in [
                (PerfSubTab::Normal, "Обычный режим"),
                (PerfSubTab::Advanced, "Расширенные настройки"),
                (PerfSubTab::Calibration, "Калибровка свитчей"),
            ] {
                let act = self.perf_sub == t;
                if ui.selectable_label(act, egui::RichText::new(lbl).color(if act { egui::Color32::WHITE } else { egui::Color32::LIGHT_GRAY })).clicked() {
                    self.perf_sub = t;
                }
            }
        });
        ui.separator();
        ui.add_space(6.0);

        match self.perf_sub {
            PerfSubTab::Normal => {
                ui.horizontal(|ui| {
                    if ui.button("Выбрать все").clicked() { self.selected = KEY_LAYOUT.iter().map(|k| k.slot).collect(); }
                    if ui.button("WASD").clicked() { self.selected = [34, 49, 50, 51].into_iter().collect(); self.sync_editors_from_selection(); }
                    if ui.button("Цифровые").clicked() { self.selected = (17..=26).collect(); }
                    if ui.button("Стрелки").clicked() { self.selected = [88, 89, 90, 91].into_iter().collect(); }
                    if ui.button("Сбросить выбор").clicked() { self.selected.clear(); }
                    ui.add_space(10.0);
                    let mut live = self.live_enabled.load(Ordering::Relaxed);
                    if toggle_switch(ui, &mut live, "Live ход (0x68)").changed() {
                        if live { self.start_live(ctx.clone()); } else { self.stop_live(); }
                    }
                });
                ui.add_space(8.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.label("Ход активации");
                        ui.label(egui::RichText::new(format!("{:.2} мм", self.edit_act)).color(ACCENT).strong());
                        ui.add(egui::Slider::new(&mut self.edit_act, 0.10..=3.30).vertical().step_by(0.01).show_value(false));
                    });
                    ui.add_space(24.0);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Выбор осей").strong());
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.edit_axis, 1, "Магнитный рисовый");
                            ui.selectable_value(&mut self.edit_axis, 2, "Ось Jade Pro");
                            ui.selectable_value(&mut self.edit_axis, 3, "Ось Magnet King");
                        });
                        ui.add_space(8.0);
                        toggle_switch(ui, &mut self.edit_rt, "Быстрая активация (Rapid Trigger)");
                        ui.add_enabled_ui(self.edit_rt, |ui| {
                            ui.add(egui::Slider::new(&mut self.edit_press_rt, 0.01..=3.30).step_by(0.01).text("Чувствительность нажатия (мм)"));
                            ui.add(egui::Slider::new(&mut self.edit_rel_rt, 0.01..=3.30).step_by(0.01).text("Сброс отпускания (мм)"));
                            toggle_switch(ui, &mut self.edit_rampage, "Режим Rampage");
                        });
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui.add(egui::Button::new("Применить к выбранным").fill(ACCENT)).clicked() {
                                for &s in &self.selected {
                                    if let Some(t) = self.triggers.get_mut(s as usize) {
                                        t.actuation_mm = self.edit_act;
                                        t.rapid_trigger = self.edit_rt;
                                        t.press_rt_mm = self.edit_press_rt;
                                        t.release_rt_mm = self.edit_rel_rt;
                                        t.rampage_mode = self.edit_rampage;
                                        t.axis_type = self.edit_axis;
                                    }
                                }
                                self.write_triggers();
                            }
                            if ui.button("Применить ко всем").clicked() {
                                for k in KEY_LAYOUT {
                                    if let Some(t) = self.triggers.get_mut(k.slot as usize) {
                                        t.actuation_mm = self.edit_act;
                                        t.rapid_trigger = self.edit_rt;
                                        t.press_rt_mm = self.edit_press_rt;
                                        t.release_rt_mm = self.edit_rel_rt;
                                        t.rampage_mode = self.edit_rampage;
                                        t.axis_type = self.edit_axis;
                                    }
                                }
                                self.write_triggers();
                            }
                        });
                    });
                    if self.live_enabled.load(Ordering::Relaxed) {
                        ui.add_space(24.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("Текущий ход выбранных").strong());
                            for &s in self.selected.iter().take(6) {
                                let nm = KEY_LAYOUT.iter().find(|k| k.slot == s).map(|k| k.name).unwrap_or("?");
                                if let Some(st) = self.live_map.get(&s) {
                                    ui.label(format!("{nm:<7}: {:.2} мм (ADC {})", st.stroke_raw as f32 / 100.0, st.adc_value));
                                }
                            }
                        });
                    }
                });
            }
            PerfSubTab::Advanced => {
                if let Some(mut st) = self.settings.clone() {
                    ui.add(egui::Slider::new(&mut st.top_dead_zone, 0.00..=1.00).step_by(0.01).text("Верхняя мёртвая зона (мм)"));
                    ui.add(egui::Slider::new(&mut st.bottom_dead_zone, 0.00..=1.00).step_by(0.01).text("Нижняя мёртвая зона (мм)"));
                    ui.add(egui::Slider::new(&mut st.key_delay, 0..=10).text("Задержка клавиш"));
                    self.settings = Some(st.clone());
                    if ui.add(egui::Button::new("Сохранить мёртвые зоны").fill(ACCENT)).clicked() {
                        self.write_settings(&st);
                    }
                }
            }
            PerfSubTab::Calibration => {
                let mut live = self.live_enabled.load(Ordering::Relaxed);
                if toggle_switch(ui, &mut live, "Мониторинг АЦП / хода в реальном времени").changed() {
                    if live { self.start_live(ctx.clone()); } else { self.stop_live(); }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new("Начать калибровку").fill(ACCENT)).clicked() {
                        if let Some(dev) = self.dev.clone() {
                            if let Ok(mut d) = dev.lock() { let _ = d.calibration_v2(true); }
                        }
                        self.status_msg = "Калибровка включена: прожмите клавиши до упора, затем нажмите Завершить.".into();
                    }
                    if ui.button("Завершить калибровку").clicked() {
                        if let Some(dev) = self.dev.clone() {
                            if let Ok(mut d) = dev.lock() { let _ = d.calibration_v2(false); }
                        }
                        self.status_msg = "Калибровка сохранена.".into();
                    }
                    if ui.button("Сбросить калибровку").clicked() {
                        if let Some(dev) = self.dev.clone() {
                            if let Ok(mut d) = dev.lock() { let _ = d.factory_reset(ResetType::ClearCalibration); }
                        }
                        self.status_msg = "Калибровка сброшена.".into();
                    }
                });
            }
        }
    }

    pub fn ui_settings(&mut self, ui: &mut egui::Ui) {
        let Some(mut st) = self.settings.clone() else { return };
        let mut changed = false;

        ui.heading("Настройки клавиатуры");
        ui.add_space(10.0);
        changed |= toggle_switch(ui, &mut st.stability_mode, "Режим стабилизации").changed();
        ui.label(egui::RichText::new("Оптимизирует алгоритм работы свитчей при экстремально малом ходе.").size(11.5).color(egui::Color32::GRAY));
        ui.add_space(8.0);
        changed |= toggle_switch(ui, &mut st.auto_calibration, "Адаптивная Динамическая Калибровка (Beta)").changed();
        ui.label(egui::RichText::new("Подстраивает параметры хода свитчей автоматически во время работы.").size(11.5).color(egui::Color32::GRAY));
        ui.add_space(8.0);
        changed |= toggle_switch(ui, &mut st.nkro, "NKRO (все клавиши одновременно)").changed();
        ui.add_space(6.0);
        let mut mac = st.system_mode == 1;
        if toggle_switch(ui, &mut mac, "Режим macOS").changed() {
            st.system_mode = u8::from(mac);
            changed = true;
        }
        ui.add_space(6.0);
        changed |= ui.add(egui::Slider::new(&mut st.sleep_time, 0..=60).text("Таймаут сна (мин)")).changed();

        ui.add_space(12.0);
        ui.label(egui::RichText::new("Частота отчёта").strong());
        ui.label(egui::RichText::new("ПРИМЕЧАНИЕ: переключение частоты опроса может кратковременно переподключить USB.").size(11.5).color(egui::Color32::from_rgb(235, 95, 95)));
        ui.horizontal(|ui| {
            for hz in [1000u16, 2000, 4000, 8000] {
                if ui.radio(st.report_rate_hz() == hz, format!("{}K", hz / 1000)).clicked() {
                    st.set_report_rate_hz(hz);
                    changed = true;
                }
            }
        });

        self.settings = Some(st.clone());
        if changed {
            self.write_settings(&st);
        }

        ui.add_space(18.0);
        ui.separator();
        ui.label(egui::RichText::new("Сбросить все настройки клавиатуры").strong());
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.confirm_reset, "Подтвердить сброс");
            ui.add_enabled_ui(self.confirm_reset, |ui| {
                let btn = egui::Button::new(egui::RichText::new("Сбросить все настройки").color(egui::Color32::BLACK))
                    .fill(egui::Color32::from_rgb(235, 130, 140));
                if ui.add(btn).clicked() {
                    if let Some(dev) = self.dev.clone() {
                        if let Ok(mut d) = dev.lock() { let _ = d.factory_reset(ResetType::All); }
                    }
                    self.confirm_reset = false;
                    self.status_msg = "Отправлен полный сброс клавиатуры.".into();
                }
            });
        });
    }
}

