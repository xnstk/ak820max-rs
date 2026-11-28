use crate::state::{AdvMode, Ak820App, KeyPaletteTab};
use crate::theme::{ACCENT, ACCENT_BG, BG_CARD, BG_PANEL, BORDER};
use ak820_proto::{
    hid_name, KeyAction, PaletteItem, BASIC_PALETTE, KEY_LAYOUT, SITE_BASIC, SITE_EXTENDED,
    SITE_SPECIAL,
};
use eframe::egui;

impl Ak820App {
    pub fn ui_custom_keys(&mut self, ui: &mut egui::Ui) {
        let sel_info = self.selected.iter().next().and_then(|s| KEY_LAYOUT.iter().find(|k| k.slot == *s));
        ui.horizontal(|ui| {
            for (t, lbl) in [
                (KeyPaletteTab::Basic, "Базовые символы"),
                (KeyPaletteTab::Extended, "Расширенные символы"),
                (KeyPaletteTab::Special, "Специальные символы"),
            ] {
                let act = self.palette_tab == t;
                if ui.selectable_label(act, egui::RichText::new(lbl).color(if act { egui::Color32::WHITE } else { egui::Color32::LIGHT_GRAY })).clicked() {
                    self.palette_tab = t;
                }
            }
            ui.add_space(12.0);
            ui.add(egui::TextEdit::singleline(&mut self.key_search).desired_width(140.0).hint_text("Поиск..."));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(k) = sel_info {
                    ui.label(egui::RichText::new(format!("Выбрана: {} (слот {})", k.name, k.slot)).color(ACCENT));
                }
            });
        });
        ui.separator();
        ui.add_space(6.0);

        let target_slot = self.selected.iter().next().copied();
        let mut chosen: Option<KeyAction> = None;

        let (items, cell_w): (&[PaletteItem], f32) = match self.palette_tab {
            KeyPaletteTab::Basic => (SITE_BASIC, 62.0),
            KeyPaletteTab::Extended => (SITE_EXTENDED, 84.0),
            KeyPaletteTab::Special => (SITE_SPECIAL, 168.0),
        };
        let q = self.key_search.trim().to_ascii_lowercase();

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for item in items {
                if !q.is_empty() && !item.label.to_ascii_lowercase().contains(&q) {
                    continue;
                }
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(cell_w, 36.0), egui::Sense::click());
                let bg = if resp.hovered() { ACCENT_BG } else { BG_CARD };
                ui.painter().rect_filled(rect, 5.0, bg);
                ui.painter().rect_stroke(rect, 5.0, egui::Stroke::new(1.2_f32, ACCENT));
                ui.painter().with_clip_rect(rect.shrink(4.0)).text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    item.label,
                    egui::FontId::proportional(11.5),
                    egui::Color32::from_rgb(240, 240, 245),
                );
                if resp.on_hover_text(item.label).clicked() {
                    chosen = Some(item.action);
                }
            }
        });

        if let (Some(slot), Some(act)) = (target_slot, chosen) {
            self.bind_key_action(slot, act);
        }
    }

    pub fn ui_advanced(&mut self, ui: &mut egui::Ui) {
        let mut pending_bind: Option<(u8, KeyAction)> = None;
        let mut pending_dks_save = false;
        let target_slot = self.selected.iter().next().copied();

        let bound: Vec<(u8, &str, KeyAction)> = KEY_LAYOUT.iter()
            .filter_map(|k| {
                let a = self.main_keys[k.slot as usize];
                if matches!(a.page_type, 8 | 9 | 10 | 11 | 12) { Some((k.slot, k.name, a)) } else { None }
            })
            .collect();

        ui.columns(3, |cols| {
            cols[0].label(egui::RichText::new("Расширенные клавиши").strong());
            cols[0].label(egui::RichText::new("Выберите клавишу сверху и режим:").size(11.5).color(egui::Color32::GRAY));
            cols[0].add_space(4.0);
            for (m, title, desc) in [
                (AdvMode::Rs, "Быстро (RS)", "Rappy Snappy: активирует более глубоко нажатую клавишу пары."),
                (AdvMode::Socd, "SOCD", "Приоритет последнего/основного нажатия для пары клавиш."),
                (AdvMode::Dks, "Динамический ход (DKS)", "До 4 действий на разных глубинах нажатия."),
                (AdvMode::Mt, "Двойное нажатие (MT)", "Клик = действие 1, удержание = действие 2."),
                (AdvMode::Tgl, "Переключатель (TGL)", "Нажатие переключает непрерывное удержание."),
            ] {
                let act = self.adv_mode == m;
                let frame = egui::Frame::none()
                    .fill(if act { ACCENT_BG } else { BG_PANEL })
                    .rounding(8.0)
                    .stroke(egui::Stroke::new(1.0_f32, if act { ACCENT } else { BORDER }))
                    .inner_margin(8.0);
                let resp = frame.show(&mut cols[0], |ui| {
                    ui.label(egui::RichText::new(title).strong().color(if act { ACCENT } else { egui::Color32::WHITE }));
                    ui.label(egui::RichText::new(desc).size(11.0).color(egui::Color32::GRAY));
                }).response;
                if resp.interact(egui::Sense::click()).clicked() {
                    self.adv_mode = m;
                }
                cols[0].add_space(4.0);
            }

            cols[1].label(egui::RichText::new(format!("Текущие связанные элементы ({}/40)", bound.len())).strong());
            cols[1].add_space(4.0);
            for (slot, kname, act) in &bound {
                cols[1].horizontal(|ui| {
                    ui.label(format!("{kname}: {}", act.describe()));
                    if ui.small_button("Удалить").clicked() {
                        pending_bind = Some((*slot, KeyAction::default()));
                    }
                });
            }

            cols[2].label(egui::RichText::new("Настройка привязки").strong());
            cols[2].add_space(6.0);
            match self.adv_mode {
                AdvMode::Rs | AdvMode::Socd | AdvMode::Mt => {
                    let k1 = BASIC_PALETTE.get(self.adv_key1_idx).map(|x| x.0).unwrap_or("A");
                    let k2 = BASIC_PALETTE.get(self.adv_key2_idx).map(|x| x.0).unwrap_or("D");
                    egui::ComboBox::from_id_salt("adv_k1").selected_text(format!("Клавиша 1: {k1}")).show_ui(&mut cols[2], |ui| {
                        for (i, (n, _)) in BASIC_PALETTE.iter().enumerate() { ui.selectable_value(&mut self.adv_key1_idx, i, *n); }
                    });
                    egui::ComboBox::from_id_salt("adv_k2").selected_text(format!("Клавиша 2: {k2}")).show_ui(&mut cols[2], |ui| {
                        for (i, (n, _)) in BASIC_PALETTE.iter().enumerate() { ui.selectable_value(&mut self.adv_key2_idx, i, *n); }
                    });
                    if self.adv_mode == AdvMode::Socd {
                        egui::ComboBox::from_id_salt("adv_sm").selected_text(format!("Режим SOCD: {}", self.socd_mode)).show_ui(&mut cols[2], |ui| {
                            ui.selectable_value(&mut self.socd_mode, 1, "1: Приоритет последнего");
                            ui.selectable_value(&mut self.socd_mode, 2, "2: Приоритет клавиши 1");
                            ui.selectable_value(&mut self.socd_mode, 3, "3: Приоритет клавиши 2");
                            ui.selectable_value(&mut self.socd_mode, 4, "4: Нейтраль");
                        });
                    }
                    if cols[2].add(egui::Button::new("Привязать к клавише").fill(ACCENT)).clicked() {
                        if let Some(slot) = target_slot {
                            let h1 = BASIC_PALETTE[self.adv_key1_idx].1;
                            let h2 = BASIC_PALETTE[self.adv_key2_idx].1;
                            let act = match self.adv_mode {
                                AdvMode::Rs => KeyAction { page_type: 12, p1: 0, p2: h1, p3: h2 },
                                AdvMode::Socd => KeyAction { page_type: 11, p1: self.socd_mode, p2: h1, p3: h2 },
                                AdvMode::Mt => KeyAction { page_type: 9, p1: h1, p2: h2, p3: 0 },
                                _ => KeyAction::default(),
                            };
                            pending_bind = Some((slot, act));
                        }
                    }
                }
                AdvMode::Tgl => {
                    let k1 = BASIC_PALETTE.get(self.adv_key1_idx).map(|x| x.0).unwrap_or("A");
                    egui::ComboBox::from_id_salt("adv_tgl").selected_text(format!("Клавиша: {k1}")).show_ui(&mut cols[2], |ui| {
                        for (i, (n, _)) in BASIC_PALETTE.iter().enumerate() { ui.selectable_value(&mut self.adv_key1_idx, i, *n); }
                    });
                    if cols[2].add(egui::Button::new("Привязать TGL").fill(ACCENT)).clicked() {
                        if let Some(slot) = target_slot {
                            let h1 = BASIC_PALETTE[self.adv_key1_idx].1;
                            pending_bind = Some((slot, KeyAction { page_type: 10, p1: h1, p2: 0, p3: 0 }));
                        }
                    }
                }
                AdvMode::Dks => {
                    cols[2].add(egui::Slider::new(&mut self.dks_edit.index, 0..=63).text("DKS слот"));
                    cols[2].add(egui::Slider::new(&mut self.dks_edit.make1, 1..=33).text("Нажатие 1 (0.1 мм)"));
                    cols[2].add(egui::Slider::new(&mut self.dks_edit.make2, 1..=33).text("Нажатие 2 (0.1 мм)"));
                    for a in 0..4 {
                        cols[2].horizontal(|ui| {
                            ui.label(format!("Действие {}:", a + 1));
                            let nm = hid_name(self.dks_edit.actions[a]);
                            egui::ComboBox::from_id_salt(format!("dks_a_{a}")).selected_text(nm).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.dks_edit.actions[a], 0, "Откл.");
                                for (n, h) in BASIC_PALETTE { ui.selectable_value(&mut self.dks_edit.actions[a], *h, *n); }
                            });
                            for st in 0..4 {
                                let lbl = match self.dks_edit.states[a][st] { 1 => "1", 2 => "H", _ => "-" };
                                if ui.small_button(lbl).clicked() {
                                    self.dks_edit.states[a][st] = (self.dks_edit.states[a][st] + 1) % 3;
                                }
                            }
                        });
                    }
                    if cols[2].add(egui::Button::new("Сохранить и привязать DKS").fill(ACCENT)).clicked() {
                        pending_dks_save = true;
                        if let Some(slot) = target_slot {
                            pending_bind = Some((slot, KeyAction { page_type: 8, p1: self.dks_edit.index, p2: 0, p3: 0 }));
                        }
                    }
                }
            }
        });

        if pending_dks_save {
            if let Some(pos) = self.dks_list.iter().position(|x| x.index == self.dks_edit.index) {
                self.dks_list[pos] = self.dks_edit;
            } else {
                self.dks_list.push(self.dks_edit);
            }
            if let Some(dev) = self.dev.clone() {
                if let Ok(mut d) = dev.lock() { let _ = d.set_dks(&self.dks_list); }
            }
        }
        if let Some((slot, act)) = pending_bind {
            self.bind_key_action(slot, act);
        }
    }
}

