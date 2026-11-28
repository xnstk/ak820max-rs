use crate::keymap::{KeyAction, KEY_LAYOUT};
use crate::protocol::{
    Ak820Device, DeviceInfo, DksEntry, KeyTrigger, LedEffect, MacroAction, MacroEntry, Settings,
};
use crate::transport::TransportError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialProfileFile {
    pub device_id: String,
    pub profile: OfficialProfileBody,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialProfileBody {
    #[serde(default)]
    pub device_info: serde_json::Value,
    pub game_mode_info: OfficialGameModeInfo,
    #[serde(default)]
    pub key_list: Vec<Vec<OfficialKeyItem>>,
    #[serde(default)]
    pub fn_key_list: Vec<Vec<OfficialKeyItem>>,
    pub led_effect: OfficialLedEffect,
    #[serde(default)]
    pub custom_led_data: Vec<OfficialCustomLed>,
    #[serde(default)]
    pub macro_data_list: Vec<OfficialMacro>,
    #[serde(default)]
    #[serde(rename = "magneticAxisRT")]
    pub magnetic_axis_rt: Vec<OfficialRtItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "magneticAxisRTConfig")]
    pub magnetic_axis_rt_config: Option<serde_json::Value>,
    #[serde(default)]
    #[serde(rename = "magneticAxisDKS")]
    pub magnetic_axis_dks: Vec<OfficialDksItem>,
    #[serde(default)]
    pub profile_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialGameModeInfo {
    pub game_mode: u8,
    pub fn_switch: u8,
    pub sleep_time: u8,
    pub key_delay: u8,
    pub report_rate: u8,
    pub system_mode: u8,
    pub tft_display_time: u8,
    pub top_dead_zone: f32,
    pub bottom_dead_zone: f32,
    pub stability_mode: u8,
    pub auto_calibration: u8,
    pub single_key_wakeup: u8,
    pub push_button_mode: u8,
    pub nkro_switch: u8,
    pub wireless_report_rate: u16,
    pub power_mode: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialKeyItem {
    pub class_name: String,
    pub value: u8,
    pub name: String,
    pub key_code: u8,
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_key: Option<OfficialUserKey>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialUserKey {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_type: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param1: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param2: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param3: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialLedEffect {
    pub mode: u8,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub driver_setting: u8,
    pub secondary_red: u8,
    pub secondary_green: u8,
    pub secondary_blue: u8,
    pub color_mode: u8,
    pub brightness: u8,
    pub speed: u8,
    pub direction: u8,
    pub effect_mode_type: u8,
    pub check_code_l: u8,
    pub check_code_h: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialCustomLed {
    pub led_id: u8,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialMacroAction {
    pub is_press: bool,
    pub action_type: u8,
    #[serde(alias = "value")]
    pub key_code: u8,
    pub delay: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialMacro {
    pub macro_id: u8,
    pub name: String,
    pub actions: Vec<OfficialMacroAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialRtItem {
    pub axis_type: u8,
    pub is_whole_fast: bool,
    pub is_rampage_mode: bool,
    pub trigger_key_stroke: f32,
    #[serde(rename = "pressRT")]
    pub press_rt: f32,
    #[serde(rename = "releaseRT")]
    pub release_rt: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct OfficialDksItem {
    pub index: u8,
    pub make_value1: u8,
    pub make_value2: u8,
    pub break_value1: u8,
    pub break_value2: u8,
    pub action1: u8,
    pub action2: u8,
    pub action3: u8,
    pub action4: u8,
    pub action1_states: [u8; 4],
    pub action2_states: [u8; 4],
    pub action3_states: [u8; 4],
    pub action4_states: [u8; 4],
}

fn user_key_to_action(u: &OfficialUserKey) -> KeyAction {
    let page = u.page.as_deref().unwrap_or("");
    let val = u.value.unwrap_or(0);
    let p1 = u.param1.unwrap_or(0);
    let p2 = u.param2.unwrap_or(0);
    let p3 = u.param3.unwrap_or(0);
    match page {
        "DEFAULT" | "" => KeyAction::default(),
        "MOUSE" => KeyAction { page_type: 1, p1: if p1 == 0 { 1 } else { p1 as u8 }, p2: val as u8, p3: 0 },
        "KEYBOARD" => KeyAction::keyboard(val as u8),
        "CONSUMER_KEY" => KeyAction::consumer(val as u16),
        "MACRO" => KeyAction { page_type: 6, p1: p1 as u8, p2: p2 as u8, p3: p3 as u8 },
        "CB" => KeyAction { page_type: 7, p1: p1 as u8, p2: p2 as u8, p3: p3 as u8 },
        "DKS" => KeyAction { page_type: 8, p1: val as u8, p2: 0, p3: 0 },
        "MT" => KeyAction { page_type: 9, p1: p1 as u8, p2: p2 as u8, p3: p3 as u8 },
        "TGL" => KeyAction { page_type: 10, p1: val as u8, p2: 0, p3: 0 },
        "SOCD" => KeyAction { page_type: 11, p1: p1 as u8, p2: p2 as u8, p3: p3 as u8 },
        "RS" => KeyAction { page_type: 12, p1: p1 as u8, p2: p2 as u8, p3: p3 as u8 },
        "FUNC" => KeyAction {
            page_type: 13,
            p1: ((val >> 16) & 0xFF) as u8,
            p2: ((val >> 8) & 0xFF) as u8,
            p3: (val & 0xFF) as u8,
        },
        "END" => KeyAction { page_type: 14, p1: p1 as u8, p2: p2 as u8, p3: 0 },
        "MPT" => KeyAction { page_type: 15, p1: p1 as u8, p2: p2 as u8, p3: p3 as u8 },
        "FUNC_V2" => {
            let (r, i) = match u.key_type {
                Some(2) => (val, 0),
                Some(1) => (0, val),
                _ => (p1, p2),
            };
            KeyAction {
                page_type: 128 | (((r >> 8) & 0x7F) as u8),
                p1: (r & 0xFF) as u8,
                p2: ((i >> 8) & 0xFF) as u8,
                p3: (i & 0xFF) as u8,
            }
        }
        _ => KeyAction::default(),
    }
}

fn action_to_user_key(a: KeyAction) -> Option<OfficialUserKey> {
    if a.page_type == 0 {
        return None;
    }
    if a.page_type >= 128 {
        let p1 = (((a.page_type & 0x7F) as u32) << 8) | a.p1 as u32;
        let p2 = ((a.p2 as u32) << 8) | a.p3 as u32;
        return Some(OfficialUserKey {
            page: Some("FUNC_V2".into()),
            param1: Some(p1),
            param2: Some(p2),
            ..Default::default()
        });
    }
    let uk = match a.page_type {
        1 => OfficialUserKey { page: Some("MOUSE".into()), param1: Some(a.p1 as u32), value: Some(a.p2 as u32), ..Default::default() },
        2 => OfficialUserKey { page: Some("KEYBOARD".into()), value: Some(a.p2 as u32), name: Some(a.describe()), ..Default::default() },
        3 => OfficialUserKey { page: Some("CONSUMER_KEY".into()), value: Some(u16::from_le_bytes([a.p1, a.p2]) as u32), ..Default::default() },
        6 => OfficialUserKey { page: Some("MACRO".into()), param1: Some(a.p1 as u32), param2: Some(a.p2 as u32), param3: Some(a.p3 as u32), ..Default::default() },
        7 => OfficialUserKey { page: Some("CB".into()), param1: Some(a.p1 as u32), param2: Some(a.p2 as u32), param3: Some(a.p3 as u32), ..Default::default() },
        8 => OfficialUserKey { page: Some("DKS".into()), value: Some(a.p1 as u32), ..Default::default() },
        9 => OfficialUserKey { page: Some("MT".into()), param1: Some(a.p1 as u32), param2: Some(a.p2 as u32), param3: Some(a.p3 as u32), ..Default::default() },
        10 => OfficialUserKey { page: Some("TGL".into()), value: Some(a.p1 as u32), ..Default::default() },
        11 => OfficialUserKey { page: Some("SOCD".into()), param1: Some(a.p1 as u32), param2: Some(a.p2 as u32), param3: Some(a.p3 as u32), ..Default::default() },
        12 => OfficialUserKey { page: Some("RS".into()), param1: Some(a.p1 as u32), param2: Some(a.p2 as u32), param3: Some(a.p3 as u32), ..Default::default() },
        13 => {
            let v = ((a.p1 as u32) << 16) | ((a.p2 as u32) << 8) | a.p3 as u32;
            OfficialUserKey { page: Some("FUNC".into()), value: Some(v), ..Default::default() }
        }
        14 => OfficialUserKey { page: Some("END".into()), param1: Some(a.p1 as u32), param2: Some(a.p2 as u32), ..Default::default() },
        15 => OfficialUserKey { page: Some("MPT".into()), param1: Some(a.p1 as u32), param2: Some(a.p2 as u32), param3: Some(a.p3 as u32), ..Default::default() },
        _ => return None,
    };
    Some(uk)
}

impl OfficialProfileFile {
    pub fn from_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let txt = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&txt)?)
    }

    pub fn save_file(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let txt = serde_json::to_string_pretty(self)?;
        fs::write(path, txt)?;
        Ok(())
    }

    pub fn extract_keys(&self, fn_layer: bool) -> Vec<KeyAction> {
        let mut out = vec![KeyAction::default(); 128];
        let rows = if fn_layer { &self.profile.fn_key_list } else { &self.profile.key_list };
        for row in rows {
            for item in row {
                if (item.value as usize) < 128 {
                    if let Some(uk) = &item.user_key {
                        out[item.value as usize] = user_key_to_action(uk);
                    }
                }
            }
        }
        out
    }

    pub fn extract_triggers(&self) -> Vec<KeyTrigger> {
        let src = if !self.profile.magnetic_axis_rt.is_empty() {
            &self.profile.magnetic_axis_rt
        } else {
            return vec![KeyTrigger::default(); 128];
        };
        let mut out = Vec::with_capacity(128);
        for item in src.iter().take(128) {
            out.push(KeyTrigger {
                axis_type: item.axis_type,
                rapid_trigger: item.is_whole_fast,
                rampage_mode: item.is_rampage_mode,
                actuation_mm: item.trigger_key_stroke,
                press_rt_mm: item.press_rt,
                release_rt_mm: item.release_rt,
            });
        }
        while out.len() < 128 {
            out.push(KeyTrigger::default());
        }
        out
    }

    pub fn extract_settings(&self) -> Settings {
        let g = &self.profile.game_mode_info;
        Settings {
            game_mode: g.game_mode,
            fn_switch: g.fn_switch,
            sleep_time: g.sleep_time,
            key_delay: g.key_delay,
            report_rate_idx: g.report_rate,
            system_mode: g.system_mode,
            top_dead_zone: g.top_dead_zone,
            bottom_dead_zone: g.bottom_dead_zone,
            stability_mode: g.stability_mode != 0,
            auto_calibration: g.auto_calibration != 0,
            single_key_wakeup: g.single_key_wakeup != 0,
            nkro: g.nkro_switch != 0,
        }
    }

    pub fn extract_led_effect(&self) -> LedEffect {
        let l = &self.profile.led_effect;
        LedEffect {
            mode: l.mode,
            red: l.red,
            green: l.green,
            blue: l.blue,
            sec_red: l.secondary_red,
            sec_green: l.secondary_green,
            sec_blue: l.secondary_blue,
            color_mode: l.color_mode,
            brightness: l.brightness,
            speed: l.speed,
            direction: l.direction,
            effect_type: l.effect_mode_type,
        }
    }

    pub fn extract_custom_leds(&self) -> Vec<[u8; 3]> {
        let mut out = vec![[0u8, 0, 0]; 128];
        for c in &self.profile.custom_led_data {
            if (c.led_id as usize) < 128 {
                out[c.led_id as usize] = [c.red, c.green, c.blue];
            }
        }
        out
    }

    pub fn extract_macros(&self) -> Vec<MacroEntry> {
        self.profile.macro_data_list.iter().map(|m| MacroEntry {
            macro_id: m.macro_id,
            name: m.name.clone(),
            actions: m.actions.iter().map(|a| MacroAction {
                is_press: a.is_press,
                action_type: a.action_type,
                key_code: a.key_code,
                delay_ms: a.delay,
            }).collect(),
        }).collect()
    }

    pub fn extract_dks(&self) -> Vec<DksEntry> {
        self.profile.magnetic_axis_dks.iter().map(|d| DksEntry {
            index: d.index,
            make1: d.make_value1,
            make2: d.make_value2,
            break1: d.break_value1,
            break2: d.break_value2,
            actions: [d.action1, d.action2, d.action3, d.action4],
            states: [d.action1_states, d.action2_states, d.action3_states, d.action4_states],
        }).collect()
    }

    pub fn from_hardware_state(
        name: &str,
        info: Option<&DeviceInfo>,
        st: &Settings,
        main_keys: &[KeyAction],
        fn_keys: &[KeyAction],
        led: &LedEffect,
        custom_leds: &[[u8; 3]],
        triggers: &[KeyTrigger],
        macros: &[MacroEntry],
        dks: &[DksEntry],
    ) -> Self {
        let build_rows = |actions: &[KeyAction]| -> Vec<Vec<OfficialKeyItem>> {
            (0..6u8).map(|r| {
                KEY_LAYOUT.iter().filter(|k| k.row == r).map(|k| OfficialKeyItem {
                    class_name: String::new(),
                    value: k.slot,
                    name: k.name.to_string(),
                    key_code: k.hid,
                    key: k.name.to_string(),
                    user_key: actions.get(k.slot as usize).copied().and_then(action_to_user_key),
                }).collect()
            }).collect()
        };

        let rt_items: Vec<OfficialRtItem> = triggers.iter().take(128).map(|t| OfficialRtItem {
            axis_type: t.axis_type,
            is_whole_fast: t.rapid_trigger,
            is_rampage_mode: t.rampage_mode,
            trigger_key_stroke: t.actuation_mm,
            press_rt: t.press_rt_mm,
            release_rt: t.release_rt_mm,
        }).collect();

        let custom_led_data: Vec<OfficialCustomLed> = (0..128u8).map(|id| {
            let c = custom_leds.get(id as usize).copied().unwrap_or([0, 0, 0]);
            OfficialCustomLed { led_id: id, red: c[0], green: c[1], blue: c[2] }
        }).collect();

        let macro_data_list: Vec<OfficialMacro> = macros.iter().map(|m| OfficialMacro {
            macro_id: m.macro_id,
            name: m.name.clone(),
            actions: m.actions.iter().map(|a| OfficialMacroAction {
                is_press: a.is_press,
                action_type: a.action_type,
                key_code: a.key_code,
                delay: a.delay_ms,
            }).collect(),
        }).collect();

        let magnetic_axis_dks: Vec<OfficialDksItem> = dks.iter().map(|d| OfficialDksItem {
            index: d.index,
            make_value1: d.make1,
            make_value2: d.make2,
            break_value1: d.break1,
            break_value2: d.break2,
            action1: d.actions[0],
            action2: d.actions[1],
            action3: d.actions[2],
            action4: d.actions[3],
            action1_states: d.states[0],
            action2_states: d.states[1],
            action3_states: d.states[2],
            action4_states: d.states[3],
        }).collect();

        let fw = info.map(|i| i.fw_version.clone()).unwrap_or_else(|| "1.11".into());
        Self {
            device_id: "3141:32945:AK820MAX".into(),
            profile: OfficialProfileBody {
                device_info: serde_json::json!({ "vid": 3141, "pid": 32945, "version": fw }),
                game_mode_info: OfficialGameModeInfo {
                    game_mode: st.game_mode,
                    fn_switch: st.fn_switch,
                    sleep_time: st.sleep_time,
                    key_delay: st.key_delay,
                    report_rate: st.report_rate_idx,
                    system_mode: st.system_mode,
                    top_dead_zone: st.top_dead_zone,
                    bottom_dead_zone: st.bottom_dead_zone,
                    stability_mode: u8::from(st.stability_mode),
                    auto_calibration: u8::from(st.auto_calibration),
                    single_key_wakeup: u8::from(st.single_key_wakeup),
                    nkro_switch: u8::from(st.nkro),
                    ..Default::default()
                },
                key_list: build_rows(main_keys),
                fn_key_list: build_rows(fn_keys),
                led_effect: OfficialLedEffect {
                    mode: led.mode,
                    red: led.red,
                    green: led.green,
                    blue: led.blue,
                    secondary_red: led.sec_red,
                    secondary_green: led.sec_green,
                    secondary_blue: led.sec_blue,
                    color_mode: led.color_mode,
                    brightness: led.brightness,
                    speed: led.speed,
                    direction: led.direction,
                    effect_mode_type: led.effect_type,
                    ..Default::default()
                },
                custom_led_data,
                macro_data_list,
                magnetic_axis_rt: rt_items,
                magnetic_axis_rt_config: None,
                magnetic_axis_dks,
                profile_name: name.to_string(),
            },
        }
    }

    pub fn apply_to_device(&self, dev: &mut Ak820Device) -> Result<(), TransportError> {
        dev.set_keys(&self.extract_keys(false), false)?;
        dev.set_keys(&self.extract_keys(true), true)?;
        dev.set_led_effect(&self.extract_led_effect())?;
        dev.set_custom_led(&self.extract_custom_leds())?;
        dev.set_magnetic_rt(&self.extract_triggers())?;
        let macros = self.extract_macros();
        if !macros.is_empty() {
            dev.set_macros(&macros)?;
        }
        let dks = self.extract_dks();
        if !dks.is_empty() {
            dev.set_dks(&dks)?;
        }
        let target_st = self.extract_settings();
        if let Ok(cur_st) = dev.get_settings() {
            let same = cur_st.report_rate_idx == target_st.report_rate_idx
                && cur_st.stability_mode == target_st.stability_mode
                && cur_st.auto_calibration == target_st.auto_calibration
                && cur_st.nkro == target_st.nkro
                && cur_st.system_mode == target_st.system_mode
                && cur_st.sleep_time == target_st.sleep_time
                && (cur_st.top_dead_zone - target_st.top_dead_zone).abs() < 0.005
                && (cur_st.bottom_dead_zone - target_st.bottom_dead_zone).abs() < 0.005;
            if !same {
                dev.set_settings(&target_st)?;
            }
        }
        Ok(())
    }
}

