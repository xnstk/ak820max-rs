use crate::keymap::{find_key, KeyAction, KEY_LAYOUT};
use crate::profile_json::OfficialProfileFile;
use crate::protocol::{
    cmd, Ak820Device, DksEntry, KeyTrigger, LedEffect, MacroAction, MacroEntry, Settings,
};
use crate::transport::{TransportError, CHUNK_SIZE, HEADER_SIZE, REPORT_SIZE};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const BIN_MAGIC: &[u8; 8] = b"AK820BN1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LedConfig {
    pub mode: u8,
    pub color_mode: u8,
    pub rgb: [u8; 3],
    pub secondary_rgb: [u8; 3],
    pub brightness: u8,
    pub speed: u8,
    pub direction: u8,
    pub effect_type: u8,
}

impl Default for LedConfig {
    fn default() -> Self {
        Self {
            mode: 15,
            color_mode: 1,
            rgb: [255, 255, 255],
            secondary_rgb: [0, 0, 0],
            brightness: 6,
            speed: 3,
            direction: 0,
            effect_type: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsConfig {
    pub rate_hz: u16,
    pub top_dead_zone: f32,
    pub bottom_dead_zone: f32,
    pub sleep_min: u8,
    pub key_delay: u8,
    pub stability: bool,
    pub auto_calibration: bool,
    pub nkro: bool,
    pub mac_mode: bool,
}

impl Default for SettingsConfig {
    fn default() -> Self {
        Self {
            rate_hz: 8000,
            top_dead_zone: 0.0,
            bottom_dead_zone: 0.0,
            sleep_min: 5,
            key_delay: 0,
            stability: true,
            auto_calibration: true,
            nkro: false,
            mac_mode: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct TriggerItem {
    pub axis: u8,
    pub rt: bool,
    pub rampage: bool,
    pub actuation: f32,
    pub press_rt: f32,
    pub release_rt: f32,
}

impl Default for TriggerItem {
    fn default() -> Self {
        Self {
            axis: 0,
            rt: false,
            rampage: false,
            actuation: 1.22,
            press_rt: 0.16,
            release_rt: 0.16,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TriggersConfig {
    pub default: TriggerItem,
    pub keys: BTreeMap<String, TriggerItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroStepDef {
    pub press: bool,
    pub action_type: u8,
    pub code: u8,
    pub delay_ms: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroEntryDef {
    pub id: u8,
    pub name: String,
    pub steps: Vec<MacroStepDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DksDef {
    pub index: u8,
    pub make1: u8,
    pub make2: u8,
    pub break1: u8,
    pub break2: u8,
    pub actions: [u8; 4],
    pub states: [[u8; 4]; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Ak820Config {
    pub name: String,
    pub led: LedConfig,
    pub settings: SettingsConfig,
    pub triggers: TriggersConfig,
    pub custom_leds: BTreeMap<String, [u8; 3]>,
    pub binds: BTreeMap<String, [u8; 4]>,
    pub fn_binds: BTreeMap<String, [u8; 4]>,
    pub macros: Vec<MacroEntryDef>,
    pub dks: Vec<DksDef>,
}

fn slot_label(slot: u8) -> String {
    KEY_LAYOUT
        .iter()
        .find(|k| k.slot == slot)
        .map(|k| k.name.to_string())
        .unwrap_or_else(|| slot.to_string())
}

fn resolve_slot(key: &str) -> Option<u8> {
    find_key(key).map(|k| k.slot).or_else(|| key.parse::<u8>().ok().filter(|&s| s < 128))
}

impl Ak820Config {
    pub fn from_json_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let txt = fs::read_to_string(path)?;
        if let Ok(cfg) = serde_json::from_str::<Ak820Config>(&txt) {
            if !cfg.name.is_empty() || txt.contains("\"triggers\"") {
                return Ok(cfg);
            }
        }
        let official: OfficialProfileFile = serde_json::from_str(&txt)?;
        Ok(Self::from_official(&official))
    }

    pub fn from_official(off: &OfficialProfileFile) -> Self {
        let st = off.extract_settings();
        let led = off.extract_led_effect();
        let mk = off.extract_keys(false);
        let fk = off.extract_keys(true);
        let rt = off.extract_triggers();
        let cled = off.extract_custom_leds();
        let macros = off.extract_macros();
        let dks = off.extract_dks();
        let name = if off.profile.profile_name.trim().is_empty() {
            "profile".into()
        } else {
            off.profile.profile_name.trim().to_string()
        };
        Self::from_hardware(&name, &st, &mk, &fk, &led, &cled, &rt, &macros, &dks)
    }

    pub fn from_hardware(
        name: &str,
        st: &Settings,
        main_keys: &[KeyAction],
        fn_keys: &[KeyAction],
        led: &LedEffect,
        custom_leds_raw: &[[u8; 3]],
        triggers_raw: &[KeyTrigger],
        macros: &[MacroEntry],
        dks: &[DksEntry],
    ) -> Self {
        let mut binds = BTreeMap::new();
        let mut fn_binds = BTreeMap::new();
        let mut custom_leds = BTreeMap::new();
        for k in KEY_LAYOUT {
            let s = k.slot as usize;
            if s < main_keys.len() && main_keys[s].page_type != 0 {
                binds.insert(k.name.to_string(), main_keys[s].to_bytes());
            }
            if s < fn_keys.len() && fn_keys[s].page_type != 0 {
                fn_binds.insert(k.name.to_string(), fn_keys[s].to_bytes());
            }
            if s < custom_leds_raw.len() && custom_leds_raw[s] != [0, 0, 0] {
                custom_leds.insert(k.name.to_string(), custom_leds_raw[s]);
            }
        }
        let def_t = KEY_LAYOUT
            .first()
            .and_then(|k| triggers_raw.get(k.slot as usize))
            .copied()
            .unwrap_or_default();
        let def_item = TriggerItem {
            axis: def_t.axis_type,
            rt: def_t.rapid_trigger,
            rampage: def_t.rampage_mode,
            actuation: def_t.actuation_mm,
            press_rt: def_t.press_rt_mm,
            release_rt: def_t.release_rt_mm,
        };
        let mut key_trigs = BTreeMap::new();
        for k in KEY_LAYOUT {
            let t = triggers_raw.get(k.slot as usize).copied().unwrap_or_default();
            if t.axis_type != def_item.axis
                || t.rapid_trigger != def_item.rt
                || t.rampage_mode != def_item.rampage
                || (t.actuation_mm - def_item.actuation).abs() > 0.005
                || (t.press_rt_mm - def_item.press_rt).abs() > 0.005
                || (t.release_rt_mm - def_item.release_rt).abs() > 0.005
            {
                key_trigs.insert(slot_label(k.slot), TriggerItem {
                    axis: t.axis_type,
                    rt: t.rapid_trigger,
                    rampage: t.rampage_mode,
                    actuation: t.actuation_mm,
                    press_rt: t.press_rt_mm,
                    release_rt: t.release_rt_mm,
                });
            }
        }
        Self {
            name: name.to_string(),
            led: LedConfig {
                mode: led.mode,
                color_mode: led.color_mode,
                rgb: [led.red, led.green, led.blue],
                secondary_rgb: [led.sec_red, led.sec_green, led.sec_blue],
                brightness: led.brightness,
                speed: led.speed,
                direction: led.direction,
                effect_type: led.effect_type,
            },
            settings: SettingsConfig {
                rate_hz: st.report_rate_hz(),
                top_dead_zone: st.top_dead_zone,
                bottom_dead_zone: st.bottom_dead_zone,
                sleep_min: st.sleep_time,
                key_delay: st.key_delay,
                stability: st.stability_mode,
                auto_calibration: st.auto_calibration,
                nkro: st.nkro,
                mac_mode: st.system_mode == 1,
            },
            triggers: TriggersConfig { default: def_item, keys: key_trigs },
            custom_leds,
            binds,
            fn_binds,
            macros: macros.iter().map(|m| MacroEntryDef {
                id: m.macro_id,
                name: m.name.clone(),
                steps: m.actions.iter().map(|a| MacroStepDef {
                    press: a.is_press,
                    action_type: a.action_type,
                    code: a.key_code,
                    delay_ms: a.delay_ms,
                }).collect(),
            }).collect(),
            dks: dks.iter().map(|d| DksDef {
                index: d.index,
                make1: d.make1,
                make2: d.make2,
                break1: d.break1,
                break2: d.break2,
                actions: d.actions,
                states: d.states,
            }).collect(),
        }
    }

    pub fn to_settings(&self) -> Settings {
        let mut st = Settings {
            game_mode: 0,
            fn_switch: 0,
            sleep_time: self.settings.sleep_min,
            key_delay: self.settings.key_delay,
            report_rate_idx: 6,
            system_mode: u8::from(self.settings.mac_mode),
            top_dead_zone: self.settings.top_dead_zone,
            bottom_dead_zone: self.settings.bottom_dead_zone,
            stability_mode: self.settings.stability,
            auto_calibration: self.settings.auto_calibration,
            single_key_wakeup: false,
            nkro: self.settings.nkro,
        };
        st.set_report_rate_hz(self.settings.rate_hz);
        st
    }

    pub fn to_led_effect(&self) -> LedEffect {
        LedEffect {
            mode: self.led.mode,
            red: self.led.rgb[0],
            green: self.led.rgb[1],
            blue: self.led.rgb[2],
            sec_red: self.led.secondary_rgb[0],
            sec_green: self.led.secondary_rgb[1],
            sec_blue: self.led.secondary_rgb[2],
            color_mode: self.led.color_mode,
            brightness: self.led.brightness,
            speed: self.led.speed,
            direction: self.led.direction,
            effect_type: self.led.effect_type,
        }
    }

    pub fn to_custom_leds(&self) -> Vec<[u8; 3]> {
        let mut out = vec![[0u8, 0, 0]; 128];
        for (k, &rgb) in &self.custom_leds {
            if let Some(s) = resolve_slot(k) {
                out[s as usize] = rgb;
            }
        }
        out
    }

    pub fn to_key_map(&self, fn_layer: bool) -> Vec<KeyAction> {
        let mut out = vec![KeyAction::default(); 128];
        let src = if fn_layer { &self.fn_binds } else { &self.binds };
        for (k, &b) in src {
            if let Some(s) = resolve_slot(k) {
                out[s as usize] = KeyAction::from_bytes(b);
            }
        }
        out
    }

    pub fn to_triggers(&self) -> Vec<KeyTrigger> {
        let def = self.triggers.default;
        let mut out = vec![KeyTrigger::default(); 128];
        for k in KEY_LAYOUT {
            out[k.slot as usize] = KeyTrigger {
                axis_type: def.axis,
                rapid_trigger: def.rt,
                rampage_mode: def.rampage,
                actuation_mm: def.actuation,
                press_rt_mm: def.press_rt,
                release_rt_mm: def.release_rt,
            };
        }
        for (k, t) in &self.triggers.keys {
            if let Some(s) = resolve_slot(k) {
                out[s as usize] = KeyTrigger {
                    axis_type: t.axis,
                    rapid_trigger: t.rt,
                    rampage_mode: t.rampage,
                    actuation_mm: t.actuation,
                    press_rt_mm: t.press_rt,
                    release_rt_mm: t.release_rt,
                };
            }
        }
        out
    }

    pub fn to_official(&self) -> OfficialProfileFile {
        let st = self.to_settings();
        let mk = self.to_key_map(false);
        let fk = self.to_key_map(true);
        let led = self.to_led_effect();
        let cled = self.to_custom_leds();
        let rt = self.to_triggers();
        let macros: Vec<MacroEntry> = self.macros.iter().map(|m| MacroEntry {
            macro_id: m.id,
            name: m.name.clone(),
            actions: m.steps.iter().map(|s| MacroAction {
                is_press: s.press,
                action_type: s.action_type,
                key_code: s.code,
                delay_ms: s.delay_ms,
            }).collect(),
        }).collect();
        let dks: Vec<DksEntry> = self.dks.iter().map(|d| DksEntry {
            index: d.index,
            make1: d.make1,
            make2: d.make2,
            break1: d.break1,
            break2: d.break2,
            actions: d.actions,
            states: d.states,
        }).collect();
        OfficialProfileFile::from_hardware_state(&self.name, None, &st, &mk, &fk, &led, &cled, &rt, &macros, &dks)
    }
}

#[derive(Debug, Clone)]
pub struct CompiledPacket {
    pub cmd: u8,
    pub check_addr: bool,
    pub pkt: [u8; REPORT_SIZE],
}

#[derive(Debug, Clone)]
pub struct CompiledProfile {
    pub packets: Vec<CompiledPacket>,
}

fn push_chunks(out: &mut Vec<CompiledPacket>, command: u8, addr_start: u16, data: &[u8], last_flag: bool) {
    let n_pkts = data.len().div_ceil(CHUNK_SIZE).max(1);
    for i in 0..n_pkts {
        let addr = addr_start.wrapping_add((i * CHUNK_SIZE) as u16);
        let rem = data.len().saturating_sub(i * CHUNK_SIZE);
        let len = if i == n_pkts - 1 { rem } else { CHUNK_SIZE };
        let mut pkt = [0u8; REPORT_SIZE];
        pkt[0] = 0xAA;
        pkt[1] = command;
        pkt[2] = len as u8;
        pkt[3] = (addr & 0xFF) as u8;
        pkt[4] = (addr >> 8) as u8;
        if last_flag && i == n_pkts - 1 {
            pkt[6] = 1;
        }
        let start = i * CHUNK_SIZE;
        if start < data.len() {
            let end = (start + CHUNK_SIZE).min(data.len());
            let slice = &data[start..end];
            pkt[HEADER_SIZE..HEADER_SIZE + slice.len()].copy_from_slice(slice);
        }
        out.push(CompiledPacket { cmd: command, check_addr: false, pkt });
    }
}

impl CompiledProfile {
    pub fn compile(cfg: &Ak820Config, rt_precision: u8) -> Self {
        let mut packets = Vec::new();

        let mut main_buf = [0u8; 512];
        for (i, a) in cfg.to_key_map(false).iter().take(128).enumerate() {
            main_buf[i * 4..i * 4 + 4].copy_from_slice(&a.to_bytes());
        }
        push_chunks(&mut packets, cmd::SET_KEY, 0, &main_buf, true);

        let mut fn_buf = [0u8; 512];
        for (i, a) in cfg.to_key_map(true).iter().take(128).enumerate() {
            fn_buf[i * 4..i * 4 + 4].copy_from_slice(&a.to_bytes());
        }
        push_chunks(&mut packets, cmd::SET_FN_KEY, 0, &fn_buf, true);

        if cfg.led.mode == 128 {
            let cleds = cfg.to_custom_leds();
            let mut cbuf = [0u8; 512];
            for (i, c) in cleds.iter().take(128).enumerate() {
                cbuf[i * 4] = i as u8;
                cbuf[i * 4 + 1] = c[0];
                cbuf[i * 4 + 2] = c[1];
                cbuf[i * 4 + 3] = c[2];
            }
            push_chunks(&mut packets, cmd::SET_CUSTOM_LED_DATA, 0, &cbuf, true);
        }

        let mut lbuf = [0u8; 16];
        lbuf[0] = cfg.led.mode;
        lbuf[1] = cfg.led.rgb[0];
        lbuf[2] = cfg.led.rgb[1];
        lbuf[3] = cfg.led.rgb[2];
        lbuf[4] = 0xFF;
        lbuf[5] = cfg.led.secondary_rgb[0];
        lbuf[6] = cfg.led.secondary_rgb[1];
        lbuf[7] = cfg.led.secondary_rgb[2];
        lbuf[8] = cfg.led.color_mode;
        lbuf[9] = cfg.led.brightness;
        lbuf[10] = cfg.led.speed;
        lbuf[11] = cfg.led.direction;
        lbuf[12] = cfg.led.effect_type;
        lbuf[14] = 0xAA;
        lbuf[15] = 0x55;
        push_chunks(&mut packets, cmd::SET_LED_EFFECT, 0, &lbuf, true);

        let mul_rt = if rt_precision > 0 { 1000.0 } else { 100.0 };
        let mul_act = if rt_precision == 2 { 1000.0 } else { 100.0 };
        let mut rt_buf = [0u8; 1024];
        for (i, t) in cfg.to_triggers().iter().take(128).enumerate() {
            let o = i * 8;
            rt_buf[o] = t.axis_type;
            rt_buf[o + 1] = u8::from(t.rapid_trigger) | (u8::from(t.rampage_mode) << 1);
            rt_buf[o + 2..o + 4].copy_from_slice(&((t.actuation_mm * mul_act).round().max(0.0) as u16).to_le_bytes());
            rt_buf[o + 4..o + 6].copy_from_slice(&((t.press_rt_mm * mul_rt).round().max(0.0) as u16).to_le_bytes());
            rt_buf[o + 6..o + 8].copy_from_slice(&((t.release_rt_mm * mul_rt).round().max(0.0) as u16).to_le_bytes());
        }
        push_chunks(&mut packets, cmd::SET_MAGNETIC_AXIS_RT, 0, &rt_buf, true);

        if !cfg.macros.is_empty() {
            let mut idx_tbl = [0u8; 400];
            let mut mpay = Vec::new();
            let mut off: u32 = 400;
            for m in &cfg.macros {
                if m.id >= 100 || m.steps.is_empty() { continue; }
                let u = m.id as usize * 4;
                idx_tbl[u..u + 4].copy_from_slice(&off.to_le_bytes());
                let len_x2 = (m.steps.len() * 2) as u16;
                mpay.extend_from_slice(&len_x2.to_le_bytes());
                mpay.extend_from_slice(&[0, 0]);
                for s in &m.steps {
                    mpay.extend_from_slice(&s.delay_ms.to_le_bytes());
                    mpay.push(s.code);
                    let flag = if s.action_type == 1 || s.action_type == 2 {
                        if s.press { 144 } else { 16 }
                    } else if s.press { 176 } else { 48 };
                    mpay.push(flag);
                }
                off += 4 + (m.steps.len() as u32) * 4;
            }
            push_chunks(&mut packets, cmd::SET_MACRO, 0, &idx_tbl, false);
            if !mpay.is_empty() {
                push_chunks(&mut packets, cmd::SET_MACRO, 400, &mpay, true);
            }
        }

        if !cfg.dks.is_empty() {
            let mut dbuf = [0u8; 1024];
            for d in &cfg.dks {
                if d.index >= 64 { continue; }
                let t = d.index as usize * 16;
                dbuf[t] = d.make1;
                dbuf[t + 1] = d.make2;
                dbuf[t + 2] = d.break1;
                dbuf[t + 3] = d.break2;
                dbuf[t + 5] = d.actions[0];
                dbuf[t + 7] = d.actions[1];
                dbuf[t + 9] = d.actions[2];
                dbuf[t + 11] = d.actions[3];
                for st in 0..4 {
                    let mut single = 0u8;
                    let mut hold = 0u8;
                    for a in 0..4 {
                        match d.states[a][st] {
                            1 => single |= 1 << a,
                            2 => hold |= 1 << a,
                            _ => {}
                        }
                    }
                    dbuf[t + 12 + st] = single | (hold << 4);
                }
            }
            push_chunks(&mut packets, cmd::SET_MAGNETIC_AXIS_DKS_DATA, 0, &dbuf, true);
        }

        let st = cfg.to_settings();
        let mut sbuf = [0u8; 56];
        sbuf[1] = st.game_mode;
        sbuf[2] = st.fn_switch;
        sbuf[3] = st.sleep_time;
        sbuf[4] = st.key_delay;
        sbuf[5] = st.report_rate_idx;
        sbuf[6] = st.system_mode;
        sbuf[8] = (st.top_dead_zone * 100.0).round().clamp(0.0, 255.0) as u8;
        sbuf[9] = (st.bottom_dead_zone * 100.0).round().clamp(0.0, 255.0) as u8;
        sbuf[11] = u8::from(st.stability_mode);
        sbuf[14] = u8::from(st.auto_calibration);
        sbuf[15] = u8::from(st.single_key_wakeup);
        sbuf[17] = u8::from(st.nkro);
        push_chunks(&mut packets, cmd::SET_GAME_MODE, 0, &sbuf, true);

        Self { packets }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(12 + self.packets.len() * 66);
        out.extend_from_slice(BIN_MAGIC);
        out.extend_from_slice(&(self.packets.len() as u32).to_le_bytes());
        for p in &self.packets {
            out.push(p.cmd);
            out.push(u8::from(p.check_addr));
            out.extend_from_slice(&p.pkt);
        }
        out
    }

    pub fn from_bytes(raw: &[u8]) -> Result<Self, String> {
        if raw.len() < 12 || &raw[..8] != BIN_MAGIC {
            return Err("Неверный заголовок .conf файла".into());
        }
        let count = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]) as usize;
        if raw.len() != 12 + count * 66 {
            return Err("Повреждён размер .conf файла".into());
        }
        let mut packets = Vec::with_capacity(count);
        for i in 0..count {
            let base = 12 + i * 66;
            let mut pkt = [0u8; REPORT_SIZE];
            pkt.copy_from_slice(&raw[base + 2..base + 66]);
            packets.push(CompiledPacket { cmd: raw[base], check_addr: raw[base + 1] != 0, pkt });
        }
        Ok(Self { packets })
    }

    pub fn save_file(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        fs::write(path, self.to_bytes())?;
        Ok(())
    }

    pub fn load_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let raw = fs::read(path)?;
        Ok(Self::from_bytes(&raw)?)
    }

    pub fn apply(&self, dev: &mut Ak820Device) -> Result<(), TransportError> {
        for p in &self.packets {
            if p.cmd == cmd::SET_GAME_MODE {
                if let Ok(cur) = dev.get_settings() {
                    let s = &p.pkt[HEADER_SIZE..];
                    if cur.report_rate_idx == s[5]
                        && cur.sleep_time == s[3]
                        && cur.key_delay == s[4]
                        && cur.system_mode == s[6]
                        && cur.stability_mode == (s[11] != 0)
                        && cur.auto_calibration == (s[14] != 0)
                        && cur.nkro == (s[17] != 0)
                        && (cur.top_dead_zone * 100.0).round() as u8 == s[8]
                        && (cur.bottom_dead_zone * 100.0).round() as u8 == s[9]
                    {
                        continue;
                    }
                }
            }
            dev.transport.send_compiled_packet(p.cmd, p.check_addr, &p.pkt, 1500)?;
        }
        Ok(())
    }

    pub fn to_config(&self, name: &str, rt_precision: u8) -> Ak820Config {
        let mut main_raw = vec![0u8; 512];
        let mut fn_raw = vec![0u8; 512];
        let mut cled_raw = vec![0u8; 512];
        let mut rt_raw = vec![0u8; 1024];
        let mut led = LedEffect {
            mode: 15, red: 255, green: 255, blue: 255, sec_red: 0, sec_green: 0, sec_blue: 0,
            color_mode: 1, brightness: 6, speed: 3, direction: 0, effect_type: 0,
        };
        let mut st = Settings {
            game_mode: 0, fn_switch: 0, sleep_time: 5, key_delay: 0, report_rate_idx: 6,
            system_mode: 0, top_dead_zone: 0.0, bottom_dead_zone: 0.0,
            stability_mode: true, auto_calibration: true, single_key_wakeup: false, nkro: false,
        };
        let copy_slice = |dst: &mut [u8], pkt: &[u8; REPORT_SIZE]| {
            let addr = u16::from_le_bytes([pkt[3], pkt[4]]) as usize;
            let len = (pkt[2] as usize).min(CHUNK_SIZE);
            if addr + len <= dst.len() {
                dst[addr..addr + len].copy_from_slice(&pkt[HEADER_SIZE..HEADER_SIZE + len]);
            }
        };
        for p in &self.packets {
            match p.cmd {
                cmd::SET_KEY => copy_slice(&mut main_raw, &p.pkt),
                cmd::SET_FN_KEY => copy_slice(&mut fn_raw, &p.pkt),
                cmd::SET_CUSTOM_LED_DATA => copy_slice(&mut cled_raw, &p.pkt),
                cmd::SET_MAGNETIC_AXIS_RT => copy_slice(&mut rt_raw, &p.pkt),
                cmd::SET_LED_EFFECT => {
                    let r = &p.pkt[HEADER_SIZE..];
                    led = LedEffect {
                        mode: r[0], red: r[1], green: r[2], blue: r[3],
                        sec_red: r[5], sec_green: r[6], sec_blue: r[7],
                        color_mode: r[8], brightness: r[9], speed: r[10],
                        direction: r[11], effect_type: r[12],
                    };
                }
                cmd::SET_GAME_MODE => {
                    let r = &p.pkt[HEADER_SIZE..];
                    st.game_mode = r[1]; st.fn_switch = r[2]; st.sleep_time = r[3];
                    st.key_delay = r[4]; st.report_rate_idx = r[5]; st.system_mode = r[6];
                    st.top_dead_zone = r[8] as f32 / 100.0;
                    st.bottom_dead_zone = r[9] as f32 / 100.0;
                    st.stability_mode = r[11] != 0;
                    st.auto_calibration = r[14] != 0;
                    st.nkro = r[17] != 0;
                }
                _ => {}
            }
        }
        let main_keys: Vec<KeyAction> = (0..128).map(|i| KeyAction::from_bytes([main_raw[i*4], main_raw[i*4+1], main_raw[i*4+2], main_raw[i*4+3]])).collect();
        let fn_keys: Vec<KeyAction> = (0..128).map(|i| KeyAction::from_bytes([fn_raw[i*4], fn_raw[i*4+1], fn_raw[i*4+2], fn_raw[i*4+3]])).collect();
        let cleds: Vec<[u8; 3]> = (0..128).map(|i| [cled_raw[i*4+1], cled_raw[i*4+2], cled_raw[i*4+3]]).collect();
        let div_rt = if rt_precision > 0 { 1000.0 } else { 100.0 };
        let div_act = if rt_precision == 2 { 1000.0 } else { 100.0 };
        let triggers: Vec<KeyTrigger> = (0..128).map(|i| {
            let t = i * 8;
            let flags = rt_raw[t + 1];
            KeyTrigger {
                axis_type: rt_raw[t],
                rapid_trigger: (flags & 1) != 0,
                rampage_mode: (flags & 2) != 0,
                actuation_mm: u16::from_le_bytes([rt_raw[t+2], rt_raw[t+3]]) as f32 / div_act,
                press_rt_mm: u16::from_le_bytes([rt_raw[t+4], rt_raw[t+5]]) as f32 / div_rt,
                release_rt_mm: u16::from_le_bytes([rt_raw[t+6], rt_raw[t+7]]) as f32 / div_rt,
            }
        }).collect();
        Ak820Config::from_hardware(name, &st, &main_keys, &fn_keys, &led, &cleds, &triggers, &[], &[])
    }
}

