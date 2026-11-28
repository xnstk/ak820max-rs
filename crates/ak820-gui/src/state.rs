use crate::theme::{apply_style, load_cyrillic_font};
use ak820_proto::{
    led_mode_name, Ak820Config, Ak820Device, CompiledProfile, DeviceInfo, DksEntry, KeyAction,
    KeyTrigger, LedEffect, MacroEntry, MagneticStatus, Settings, KEY_LAYOUT,
};
use eframe::egui;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    CustomKeys,
    Lighting,
    Macros,
    Performance,
    AdvancedKeys,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyPaletteTab {
    Basic,
    Extended,
    Special,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerfSubTab {
    Normal,
    Advanced,
    Calibration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvMode {
    Rs,
    Socd,
    Dks,
    Mt,
    Tgl,
}

pub enum DialogEvent {
    Import(PathBuf),
    ExportConf(PathBuf),
    ExportJson(PathBuf),
}

pub struct Ak820App {
    pub dev: Option<Arc<Mutex<Ak820Device>>>,
    pub info: Option<DeviceInfo>,
    pub settings: Option<Settings>,
    pub led: Option<LedEffect>,
    pub custom_leds: Vec<[u8; 3]>,
    pub triggers: Vec<KeyTrigger>,
    pub main_keys: Vec<KeyAction>,
    pub fn_keys: Vec<KeyAction>,
    pub macros: Vec<MacroEntry>,
    pub dks_list: Vec<DksEntry>,

    pub nav: NavTab,
    pub selected: BTreeSet<u8>,
    pub status_msg: String,

    pub profiles: Vec<String>,
    pub active_profile: String,
    pub new_profile_name: String,
    pub dialog_rx: Option<mpsc::Receiver<DialogEvent>>,
    pub show_export_modal: bool,

    pub edit_fn_layer: bool,
    pub palette_tab: KeyPaletteTab,
    pub key_search: String,

    pub hex_input: String,
    pub paint_rgb: [u8; 3],

    pub sel_macro_idx: usize,
    pub macro_is_mouse: bool,
    pub macro_key_idx: usize,
    pub macro_delay: u16,

    pub perf_sub: PerfSubTab,
    pub edit_act: f32,
    pub edit_rt: bool,
    pub edit_press_rt: f32,
    pub edit_rel_rt: f32,
    pub edit_rampage: bool,
    pub edit_axis: u8,
    pub live_enabled: Arc<AtomicBool>,
    pub live_rx: Option<mpsc::Receiver<Vec<MagneticStatus>>>,
    pub live_map: HashMap<u8, MagneticStatus>,

    pub adv_mode: AdvMode,
    pub adv_key1_idx: usize,
    pub adv_key2_idx: usize,
    pub socd_mode: u8,
    pub dks_edit: DksEntry,

    pub confirm_reset: bool,
}

fn profiles_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".config/ak820max/profiles")
}

impl Ak820App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_cyrillic_font(&cc.egui_ctx);
        apply_style(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut app = Self {
            dev: None,
            info: None,
            settings: None,
            led: None,
            custom_leds: vec![[255, 255, 255]; 128],
            triggers: vec![KeyTrigger::default(); 128],
            main_keys: vec![KeyAction::default(); 128],
            fn_keys: vec![KeyAction::default(); 128],
            macros: Vec::new(),
            dks_list: Vec::new(),
            nav: NavTab::CustomKeys,
            selected: [34].into_iter().collect(),
            status_msg: "Подключение...".into(),
            profiles: Vec::new(),
            active_profile: "profile".into(),
            new_profile_name: String::new(),
            dialog_rx: None,
            show_export_modal: false,
            edit_fn_layer: false,
            palette_tab: KeyPaletteTab::Basic,
            key_search: String::new(),
            hex_input: "#ffffff".into(),
            paint_rgb: [255, 106, 0],
            sel_macro_idx: 0,
            macro_is_mouse: false,
            macro_key_idx: 0,
            macro_delay: 15,
            perf_sub: PerfSubTab::Normal,
            edit_act: 1.22,
            edit_rt: false,
            edit_press_rt: 0.16,
            edit_rel_rt: 0.16,
            edit_rampage: false,
            edit_axis: 1,
            live_enabled: Arc::new(AtomicBool::new(false)),
            live_rx: None,
            live_map: HashMap::new(),
            adv_mode: AdvMode::Rs,
            adv_key1_idx: 0,
            adv_key2_idx: 3,
            socd_mode: 1,
            dks_edit: DksEntry {
                index: 0, make1: 10, make2: 28, break1: 28, break2: 10,
                actions: [4, 0, 0, 0], states: [[1, 0, 0, 0]; 4],
            },
            confirm_reset: false,
        };
        app.scan_profiles();
        app.reconnect();
        app
    }

    pub fn scan_profiles(&mut self) {
        let dir = profiles_dir();
        let _ = fs::create_dir_all(&dir);
        let mut set = BTreeSet::new();
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let path = e.path();
                if let Some(ext) = path.extension().and_then(|x| x.to_str()) {
                    if ext == "conf" || ext == "json" {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            set.insert(stem.to_string());
                        }
                    }
                }
            }
        }
        let mut names: Vec<String> = set.into_iter().collect();
        if names.is_empty() {
            names.push("profile".into());
        }
        self.profiles = names;
    }

    fn current_ak820_config(&self, name: &str) -> Ak820Config {
        let st = self.settings.clone().unwrap_or(Settings {
            game_mode: 0, fn_switch: 0, sleep_time: 5, key_delay: 0, report_rate_idx: 6,
            system_mode: 0, top_dead_zone: 0.0, bottom_dead_zone: 0.0,
            stability_mode: true, auto_calibration: true, single_key_wakeup: false, nkro: false,
        });
        let led = self.led.clone().unwrap_or(LedEffect {
            mode: 15, red: 255, green: 255, blue: 255, sec_red: 0, sec_green: 0, sec_blue: 0,
            color_mode: 1, brightness: 6, speed: 3, direction: 0, effect_type: 0,
        });
        Ak820Config::from_hardware(
            name, &st, &self.main_keys, &self.fn_keys, &led, &self.custom_leds,
            &self.triggers, &self.macros, &self.dks_list,
        )
    }

    pub fn save_local_profile(&mut self, name: &str) {
        let dir = profiles_dir();
        let _ = fs::create_dir_all(&dir);
        let cfg = self.current_ak820_config(name);
        let rt_prec = self.info.as_ref().map(|i| i.rt_precision).unwrap_or(0);
        let compiled = CompiledProfile::compile(&cfg, rt_prec);
        let ok_conf = compiled.save_file(&dir.join(format!("{name}.conf"))).is_ok();
        let ok_json = cfg.to_official().save_file(&dir.join(format!("{name}.json"))).is_ok();
        if ok_conf || ok_json {
            self.active_profile = name.to_string();
            self.scan_profiles();
            self.status_msg = format!("Профиль «{name}» скомпилирован (.conf, {} пак.) и сохранён (.json).", compiled.packets.len());
        }
    }

    fn hydrate_from_config(&mut self, cfg: &Ak820Config, name: &str) {
        self.settings = Some(cfg.to_settings());
        self.main_keys = cfg.to_key_map(false);
        self.fn_keys = cfg.to_key_map(true);
        let led = cfg.to_led_effect();
        self.hex_input = format!("#{:02x}{:02x}{:02x}", led.red, led.green, led.blue);
        self.led = Some(led);
        self.custom_leds = cfg.to_custom_leds();
        self.triggers = cfg.to_triggers();
        self.active_profile = name.to_string();
        self.sync_editors_from_selection();
    }

    pub fn apply_compiled(&mut self, compiled: &CompiledProfile, cfg: &Ak820Config, name: &str) {
        self.hydrate_from_config(cfg, name);
        let mut err_msg = None;
        if let Some(dev) = self.dev.clone() {
            if let Ok(mut d) = dev.lock() {
                if let Err(e) = compiled.apply(&mut d) {
                    err_msg = Some(format!("Ошибка применения: {e}"));
                }
            }
        } else {
            err_msg = Some("Клавиатура не подключена".into());
        }
        self.status_msg = err_msg.unwrap_or_else(|| {
            format!("Профиль «{name}» применён напрямую ({} скомпил. пакетов).", compiled.packets.len())
        });
    }

    pub fn delete_local_profile(&mut self, name: &str) {
        let dir = profiles_dir();
        let _ = fs::remove_file(dir.join(format!("{name}.conf")));
        let _ = fs::remove_file(dir.join(format!("{name}.json")));
        self.scan_profiles();
        if self.active_profile == name {
            self.active_profile = self.profiles.first().cloned().unwrap_or_else(|| "profile".into());
        }
        self.status_msg = format!("Профиль «{name}» удалён.");
    }

    pub fn load_local_profile(&mut self, name: &str) {
        let dir = profiles_dir();
        let conf_path = dir.join(format!("{name}.conf"));
        let json_path = dir.join(format!("{name}.json"));
        let rt_prec = self.info.as_ref().map(|i| i.rt_precision).unwrap_or(0);

        if conf_path.exists() {
            match CompiledProfile::load_file(&conf_path) {
                Ok(compiled) => {
                    let cfg = compiled.to_config(name, rt_prec);
                    self.apply_compiled(&compiled, &cfg, name);
                    return;
                }
                Err(e) => self.status_msg = format!("Ошибка .conf: {e}"),
            }
        }
        match Ak820Config::from_json_file(&json_path) {
            Ok(cfg) => {
                let compiled = CompiledProfile::compile(&cfg, rt_prec);
                let _ = compiled.save_file(&conf_path);
                self.apply_compiled(&compiled, &cfg, name);
            }
            Err(e) => {
                self.active_profile = name.to_string();
                self.status_msg = format!("Ошибка чтения профиля {name}: {e}");
            }
        }
    }

    pub fn open_import_dialog(&mut self, ctx: egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.dialog_rx = Some(rx);
        std::thread::spawn(move || {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Импорт конфига (.conf или .json)")
                .add_filter("Конфиги AK820MAX (.conf, .json)", &["conf", "json"])
                .pick_file()
            {
                let _ = tx.send(DialogEvent::Import(path));
                ctx.request_repaint();
            }
        });
    }

    pub fn open_export_conf_dialog(&mut self, ctx: egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.dialog_rx = Some(rx);
        let default_name = format!("{}.conf", self.active_profile);
        std::thread::spawn(move || {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Экспорт в нативный формат (.conf)")
                .add_filter("Скомпилированный конфиг (.conf)", &["conf"])
                .set_file_name(&default_name)
                .save_file()
            {
                let _ = tx.send(DialogEvent::ExportConf(path));
                ctx.request_repaint();
            }
        });
    }

    pub fn open_export_json_dialog(&mut self, ctx: egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.dialog_rx = Some(rx);
        let default_name = format!("{}.json", self.active_profile);
        std::thread::spawn(move || {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Экспорт в стандартный формат (.json)")
                .add_filter("Официальный JSON (.json)", &["json"])
                .set_file_name(&default_name)
                .save_file()
            {
                let _ = tx.send(DialogEvent::ExportJson(path));
                ctx.request_repaint();
            }
        });
    }

    pub fn import_profile_file(&mut self, path: &PathBuf) {
        let rt_prec = self.info.as_ref().map(|i| i.rt_precision).unwrap_or(0);
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("imported").to_string();
        if let Ok(raw) = fs::read(path) {
            if raw.len() >= 8 && &raw[..8] == b"AK820BN1" {
                match CompiledProfile::from_bytes(&raw) {
                    Ok(compiled) => {
                        let cfg = compiled.to_config(&stem, rt_prec);
                        let _ = fs::create_dir_all(profiles_dir());
                        let _ = compiled.save_file(&profiles_dir().join(format!("{stem}.conf")));
                        let _ = cfg.to_official().save_file(&profiles_dir().join(format!("{stem}.json")));
                        self.scan_profiles();
                        self.apply_compiled(&compiled, &cfg, &stem);
                        return;
                    }
                    Err(e) => {
                        self.status_msg = format!("Ошибка .conf: {e}");
                        return;
                    }
                }
            }
        }
        match Ak820Config::from_json_file(path) {
            Ok(cfg) => {
                let name = if cfg.name.trim().is_empty() { stem } else { cfg.name.trim().to_string() };
                let compiled = CompiledProfile::compile(&cfg, rt_prec);
                let _ = fs::create_dir_all(profiles_dir());
                let _ = compiled.save_file(&profiles_dir().join(format!("{name}.conf")));
                let _ = cfg.to_official().save_file(&profiles_dir().join(format!("{name}.json")));
                self.scan_profiles();
                self.apply_compiled(&compiled, &cfg, &name);
            }
            Err(e) => self.status_msg = format!("Ошибка импорта: {e}"),
        }
    }

    pub fn export_conf_file(&mut self, target: &PathBuf) {
        let cfg = self.current_ak820_config(&self.active_profile);
        let rt_prec = self.info.as_ref().map(|i| i.rt_precision).unwrap_or(0);
        let compiled = CompiledProfile::compile(&cfg, rt_prec);
        match compiled.save_file(target) {
            Ok(()) => self.status_msg = format!("Скомпилировано и сохранено в {}", target.display()),
            Err(e) => self.status_msg = format!("Ошибка экспорта .conf: {e}"),
        }
    }

    pub fn export_json_file(&mut self, target: &PathBuf) {
        let cfg = self.current_ak820_config(&self.active_profile);
        match cfg.to_official().save_file(target) {
            Ok(()) => self.status_msg = format!("Стандартный JSON сохранён в {}", target.display()),
            Err(e) => self.status_msg = format!("Ошибка экспорта .json: {e}"),
        }
    }

    pub fn reconnect(&mut self) {
        self.stop_live();
        match Ak820Device::open() {
            Ok(d) => {
                self.dev = Some(Arc::new(Mutex::new(d)));
                self.refresh_all();
            }
            Err(e) => {
                self.dev = None;
                self.status_msg = format!("Не подключено: {e}");
            }
        }
    }

    pub fn refresh_all(&mut self) {
        let Some(dev) = self.dev.clone() else { return };
        let res = {
            let Ok(mut d) = dev.lock() else { return };
            (
                d.get_device_info(),
                d.get_settings(),
                d.get_led_effect(),
                d.get_custom_led(),
                d.get_magnetic_rt(),
                d.get_keys(false),
                d.get_keys(true),
                d.get_macros(),
                d.get_dks(),
                d.transport.path.display().to_string(),
            )
        };
        if let (Ok(info), Ok(st), Ok(led), Ok(cled), Ok(rt), Ok(mk), Ok(fk), Ok(mac), Ok(dks), path) = res {
            self.hex_input = format!("#{:02x}{:02x}{:02x}", led.red, led.green, led.blue);
            self.status_msg = format!("Проводное | {path} | v{} | {} Hz", info.fw_version, st.report_rate_hz());
            self.info = Some(info);
            self.settings = Some(st);
            self.led = Some(led);
            self.custom_leds = cled;
            self.triggers = rt;
            self.main_keys = mk;
            self.fn_keys = fk;
            self.macros = mac;
            self.dks_list = dks;
            self.sync_editors_from_selection();
            if !profiles_dir().join(format!("{}.conf", self.active_profile)).exists() {
                let cur = self.active_profile.clone();
                self.save_local_profile(&cur);
            }
        } else {
            self.status_msg = "Ошибка чтения части параметров с клавиатуры.".into();
        }
    }

    pub fn sync_editors_from_selection(&mut self) {
        if let Some(&slot) = self.selected.iter().next() {
            if let Some(t) = self.triggers.get(slot as usize) {
                self.edit_act = t.actuation_mm.clamp(0.10, 3.30);
                self.edit_rt = t.rapid_trigger;
                self.edit_press_rt = t.press_rt_mm.clamp(0.01, 3.30);
                self.edit_rel_rt = t.release_rt_mm.clamp(0.01, 3.30);
                self.edit_rampage = t.rampage_mode;
                self.edit_axis = if t.axis_type == 0 { 1 } else { t.axis_type };
            }
        }
    }

    pub fn start_live(&mut self, ctx: egui::Context) {
        if self.live_enabled.load(Ordering::Relaxed) { return; }
        let Some(dev) = self.dev.clone() else { return };
        self.live_enabled.store(true, Ordering::Relaxed);
        let flag = self.live_enabled.clone();
        let (tx, rx) = mpsc::channel();
        self.live_rx = Some(rx);
        std::thread::spawn(move || {
            let all_slots: Vec<u8> = KEY_LAYOUT.iter().map(|k| k.slot).collect();
            while flag.load(Ordering::Relaxed) {
                let res = {
                    if let Ok(mut d) = dev.lock() { d.get_magnetic_status(&all_slots) } else { break }
                };
                if let Ok(list) = res {
                    if tx.send(list).is_err() { break; }
                    ctx.request_repaint();
                }
                std::thread::sleep(Duration::from_millis(35));
            }
        });
    }

    pub fn stop_live(&mut self) {
        self.live_enabled.store(false, Ordering::Relaxed);
        self.live_rx = None;
        self.live_map.clear();
    }

    pub fn bind_key_action(&mut self, slot: u8, act: KeyAction) {
        let fn_l = self.edit_fn_layer;
        if fn_l { self.fn_keys[slot as usize] = act; } else { self.main_keys[slot as usize] = act; }
        let res = {
            let Some(dev) = self.dev.clone() else { return };
            let Ok(mut d) = dev.lock() else { return };
            let map = if fn_l { &self.fn_keys } else { &self.main_keys };
            d.set_keys(map, fn_l)
        };
        match res {
            Ok(()) => self.status_msg = format!("Слот {slot} -> {}", act.describe()),
            Err(e) => self.status_msg = format!("Ошибка записи: {e}"),
        }
    }

    pub fn write_triggers(&mut self) {
        let res = {
            let Some(dev) = self.dev.clone() else { return };
            let Ok(mut d) = dev.lock() else { return };
            d.set_magnetic_rt(&self.triggers)
        };
        match res {
            Ok(()) => self.status_msg = "Настройки магнитных свитчей сохранены.".into(),
            Err(e) => self.status_msg = format!("Ошибка записи: {e}"),
        }
    }

    pub fn write_custom_led(&mut self) {
        let res = {
            let Some(dev) = self.dev.clone() else { return };
            let Ok(mut d) = dev.lock() else { return };
            d.set_custom_led(&self.custom_leds)
        };
        match res {
            Ok(()) => self.status_msg = "Покавишный RGB сохранён.".into(),
            Err(e) => self.status_msg = format!("Ошибка RGB: {e}"),
        }
    }

    pub fn write_led_effect(&mut self, led: &LedEffect) {
        let res = {
            let Some(dev) = self.dev.clone() else { return };
            let Ok(mut d) = dev.lock() else { return };
            d.set_led_effect(led)
        };
        match res {
            Ok(()) => self.status_msg = format!("Свет: {}", led_mode_name(led.mode)),
            Err(e) => self.status_msg = format!("Ошибка подсветки: {e}"),
        }
    }

    pub fn write_settings(&mut self, st: &Settings) {
        let res = {
            let Some(dev) = self.dev.clone() else { return };
            let Ok(mut d) = dev.lock() else { return };
            d.set_settings(st)
        };
        match res {
            Ok(()) => self.status_msg = format!("Настройки сохранены ({} Hz).", st.report_rate_hz()),
            Err(e) => self.status_msg = format!("Ошибка сохранения: {e}"),
        }
    }
}

