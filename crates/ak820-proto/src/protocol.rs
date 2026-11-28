use crate::keymap::KeyAction;
use crate::transport::{HidRawTransport, TransportError};

pub mod cmd {
    pub const SET_FACTORY_RESET: u8 = 0x0F;
    pub const GET_DEVICE_INFO: u8 = 0x10;
    pub const GET_GAME_MODE: u8 = 0x11;
    pub const GET_KEY: u8 = 0x12;
    pub const GET_LED_EFFECT: u8 = 0x13;
    pub const GET_CUSTOM_LED_DATA: u8 = 0x14;
    pub const GET_MACRO: u8 = 0x15;
    pub const GET_FN_KEY: u8 = 0x16;
    pub const GET_MAGNETIC_AXIS_RT: u8 = 0x17;
    pub const GET_MAGNETIC_AXIS_DKS_DATA: u8 = 0x18;
    pub const SET_GAME_MODE: u8 = 0x21;
    pub const SET_KEY: u8 = 0x22;
    pub const SET_LED_EFFECT: u8 = 0x23;
    pub const SET_CUSTOM_LED_DATA: u8 = 0x24;
    pub const SET_MACRO: u8 = 0x25;
    pub const SET_FN_KEY: u8 = 0x26;
    pub const SET_MAGNETIC_AXIS_RT: u8 = 0x27;
    pub const SET_MAGNETIC_AXIS_DKS_DATA: u8 = 0x28;
    pub const CLEAR_LED_DATA: u8 = 0x36;
    pub const GET_MAGNETIC_AXIS_STATUS: u8 = 0x68;
    pub const SET_CALIBRATION_ON_V2: u8 = 0x69;
    pub const SET_CALIBRATION_OFF_V2: u8 = 0x6A;
    pub const SET_PROFILE: u8 = 0x90;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ResetType {
    Keys = 1,
    Lighting = 2,
    Macro = 4,
    ClearCalibration = 5,
    All = 255,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AxisType {
    Default = 1,
    Jade = 2,
    King = 3,
}

#[derive(Debug, Clone, Copy)]
pub struct LedModeInfo {
    pub id: u8,
    pub name: &'static str,
    pub has_color: bool,
    pub has_speed: bool,
}

pub const LED_MODES: &[LedModeInfo] = &[
    LedModeInfo { id: 1, name: "Статический", has_color: true, has_speed: false },
    LedModeInfo { id: 2, name: "Одиночный вкл", has_color: true, has_speed: true },
    LedModeInfo { id: 3, name: "Одиночный выкл", has_color: true, has_speed: true },
    LedModeInfo { id: 4, name: "Звёзды", has_color: true, has_speed: true },
    LedModeInfo { id: 5, name: "Снегопад", has_color: true, has_speed: true },
    LedModeInfo { id: 6, name: "Цветы", has_color: false, has_speed: true },
    LedModeInfo { id: 7, name: "Дыхание", has_color: true, has_speed: true },
    LedModeInfo { id: 8, name: "Спектр", has_color: false, has_speed: true },
    LedModeInfo { id: 9, name: "Фонтан", has_color: true, has_speed: true },
    LedModeInfo { id: 10, name: "Цветные волны", has_color: true, has_speed: true },
    LedModeInfo { id: 11, name: "По течению", has_color: true, has_speed: true },
    LedModeInfo { id: 12, name: "Извивы пиков", has_color: true, has_speed: true },
    LedModeInfo { id: 13, name: "Готов к запуску", has_color: true, has_speed: true },
    LedModeInfo { id: 14, name: "Два зайца", has_color: true, has_speed: true },
    LedModeInfo { id: 15, name: "Волны ряби", has_color: true, has_speed: true },
    LedModeInfo { id: 16, name: "Непрерывный поток", has_color: true, has_speed: true },
    LedModeInfo { id: 17, name: "Горы в слоях", has_color: true, has_speed: true },
    LedModeInfo { id: 18, name: "Лёгкий дождь", has_color: true, has_speed: true },
    LedModeInfo { id: 19, name: "Туда-сюда", has_color: true, has_speed: true },
    LedModeInfo { id: 128, name: "Настраиваемый", has_color: true, has_speed: false },
];

pub fn led_mode_name(id: u8) -> &'static str {
    LED_MODES.iter().find(|m| m.id == id).map(|m| m.name).unwrap_or("Эффект")
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub rom_size: u8,
    pub macro_space: u16,
    pub vid: u16,
    pub pid: u16,
    pub fw_version: String,
    pub sensor: u16,
    pub axis_info: u16,
    pub current_profile: u8,
    pub max_profile: u8,
    pub rt_precision: u8,
    pub frame_version: u8,
    pub lighting_version: u8,
    pub fw_status: u8,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub game_mode: u8,
    pub fn_switch: u8,
    pub sleep_time: u8,
    pub key_delay: u8,
    pub report_rate_idx: u8,
    pub system_mode: u8,
    pub top_dead_zone: f32,
    pub bottom_dead_zone: f32,
    pub stability_mode: bool,
    pub auto_calibration: bool,
    pub single_key_wakeup: bool,
    pub nkro: bool,
}

impl Settings {
    pub fn report_rate_hz(&self) -> u16 {
        match self.report_rate_idx {
            0 => 125,
            1 => 250,
            2 => 500,
            3 => 1000,
            4 => 2000,
            5 => 4000,
            6 => 8000,
            _ => 0,
        }
    }

    pub fn set_report_rate_hz(&mut self, hz: u16) -> bool {
        self.report_rate_idx = match hz {
            125 => 0,
            250 => 1,
            500 => 2,
            1000 => 3,
            2000 => 4,
            4000 => 5,
            8000 => 6,
            _ => return false,
        };
        true
    }
}

#[derive(Debug, Clone)]
pub struct LedEffect {
    pub mode: u8,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub sec_red: u8,
    pub sec_green: u8,
    pub sec_blue: u8,
    pub color_mode: u8,
    pub brightness: u8,
    pub speed: u8,
    pub direction: u8,
    pub effect_type: u8,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct KeyTrigger {
    pub axis_type: u8,
    pub rapid_trigger: bool,
    pub rampage_mode: bool,
    pub actuation_mm: f32,
    pub press_rt_mm: f32,
    pub release_rt_mm: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct MagneticStatus {
    pub slot: u8,
    pub cal_status: u8,
    pub adc_value: u16,
    pub stroke_raw: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroAction {
    pub is_press: bool,
    pub action_type: u8, // 3 = keyboard, 1/2 = mouse
    pub key_code: u8,
    pub delay_ms: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroEntry {
    pub macro_id: u8,
    pub name: String,
    pub actions: Vec<MacroAction>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DksEntry {
    pub index: u8,
    pub make1: u8,
    pub make2: u8,
    pub break1: u8,
    pub break2: u8,
    pub actions: [u8; 4],
    pub states: [[u8; 4]; 4], // [action_idx][stage_idx]: 0=none, 1=single, 2=hold
}

pub struct Ak820Device {
    pub transport: HidRawTransport,
    pub rt_precision: u8,
}

impl Ak820Device {
    pub fn open() -> Result<Self, TransportError> {
        let mut dev = Self {
            transport: HidRawTransport::open_default()?,
            rt_precision: 0,
        };
        if let Ok(info) = dev.get_device_info() {
            dev.rt_precision = info.rt_precision;
        }
        Ok(dev)
    }

    pub fn get_device_info(&mut self) -> Result<DeviceInfo, TransportError> {
        let d = self.transport.nx_transfer(cmd::GET_DEVICE_INFO, 48, 0, None, true, false, 1000, 3)?;
        let fw_num = ((d[8] & 0x0F) as u16) + (((d[8] >> 4) as u16) * 10) + (d[9] as u16) * 100;
        let info = DeviceInfo {
            rom_size: d[0],
            macro_space: u16::from_le_bytes([d[2], d[3]]),
            vid: u16::from_le_bytes([d[4], d[5]]),
            pid: u16::from_le_bytes([d[6], d[7]]),
            fw_version: format!("{:.2}", fw_num as f32 / 100.0),
            sensor: u16::from_le_bytes([d[10], d[11]]),
            axis_info: u16::from_le_bytes([d[20], d[21]]),
            current_profile: d[19],
            max_profile: d[33],
            rt_precision: d[29],
            frame_version: d[30],
            lighting_version: d[31],
            fw_status: d[32],
        };
        self.rt_precision = info.rt_precision;
        Ok(info)
    }

    pub fn get_settings(&mut self) -> Result<Settings, TransportError> {
        let r = self.transport.nx_transfer(cmd::GET_GAME_MODE, 56, 0, None, true, false, 1000, 3)?;
        Ok(Settings {
            game_mode: r[1],
            fn_switch: r[2],
            sleep_time: r[3],
            key_delay: r[4],
            report_rate_idx: r[5],
            system_mode: r[6],
            top_dead_zone: r[8] as f32 / 100.0,
            bottom_dead_zone: r[9] as f32 / 100.0,
            stability_mode: r[11] != 0,
            auto_calibration: r[14] != 0,
            single_key_wakeup: r[15] != 0,
            nkro: r[17] != 0,
        })
    }

    pub fn set_settings(&mut self, s: &Settings) -> Result<(), TransportError> {
        let mut a = [0u8; 56];
        a[1] = s.game_mode;
        a[2] = s.fn_switch;
        a[3] = s.sleep_time;
        a[4] = s.key_delay;
        a[5] = s.report_rate_idx;
        a[6] = s.system_mode;
        a[8] = (s.top_dead_zone * 100.0).round().clamp(0.0, 255.0) as u8;
        a[9] = (s.bottom_dead_zone * 100.0).round().clamp(0.0, 255.0) as u8;
        a[11] = u8::from(s.stability_mode);
        a[14] = u8::from(s.auto_calibration);
        a[15] = u8::from(s.single_key_wakeup);
        a[17] = u8::from(s.nkro);
        self.transport.nx_transfer(cmd::SET_GAME_MODE, 56, 0, Some(&a), true, false, 1000, 3)?;
        Ok(())
    }

    pub fn get_led_effect(&mut self) -> Result<LedEffect, TransportError> {
        let r = self.transport.nx_transfer(cmd::GET_LED_EFFECT, 16, 0, None, true, false, 1000, 3)?;
        Ok(LedEffect {
            mode: r[0],
            red: r[1],
            green: r[2],
            blue: r[3],
            sec_red: r[5],
            sec_green: r[6],
            sec_blue: r[7],
            color_mode: r[8],
            brightness: r[9],
            speed: r[10],
            direction: r[11],
            effect_type: r[12],
        })
    }

    pub fn set_led_effect(&mut self, e: &LedEffect) -> Result<(), TransportError> {
        let mut a = [0u8; 16];
        a[0] = e.mode;
        a[1] = e.red;
        a[2] = e.green;
        a[3] = e.blue;
        a[4] = 0xFF;
        a[5] = e.sec_red;
        a[6] = e.sec_green;
        a[7] = e.sec_blue;
        a[8] = e.color_mode;
        a[9] = e.brightness;
        a[10] = e.speed;
        a[11] = e.direction;
        a[12] = e.effect_type;
        a[14] = 0xAA;
        a[15] = 0x55;
        self.transport.nx_transfer(cmd::SET_LED_EFFECT, 16, 0, Some(&a), true, false, 1000, 3)?;
        Ok(())
    }

    pub fn get_custom_led(&mut self) -> Result<Vec<[u8; 3]>, TransportError> {
        let r = self.transport.nx_transfer(cmd::GET_CUSTOM_LED_DATA, 512, 0, None, true, false, 1000, 3)?;
        Ok((0..128).map(|i| [r[i * 4 + 1], r[i * 4 + 2], r[i * 4 + 3]]).collect())
    }

    pub fn set_custom_led(&mut self, rgb: &[[u8; 3]]) -> Result<(), TransportError> {
        let mut buf = vec![0u8; 512];
        for (i, c) in rgb.iter().take(128).enumerate() {
            buf[i * 4] = i as u8;
            buf[i * 4 + 1] = c[0];
            buf[i * 4 + 2] = c[1];
            buf[i * 4 + 3] = c[2];
        }
        self.transport.nx_transfer(cmd::SET_CUSTOM_LED_DATA, 512, 0, Some(&buf), true, false, 2000, 3)?;
        Ok(())
    }

    pub fn get_keys(&mut self, fn_layer: bool) -> Result<Vec<KeyAction>, TransportError> {
        let c = if fn_layer { cmd::GET_FN_KEY } else { cmd::GET_KEY };
        let r = self.transport.nx_transfer(c, 512, 0, None, true, false, 1000, 3)?;
        Ok((0..128)
            .map(|i| KeyAction::from_bytes([r[i * 4], r[i * 4 + 1], r[i * 4 + 2], r[i * 4 + 3]]))
            .collect())
    }

    pub fn set_keys(&mut self, actions: &[KeyAction], fn_layer: bool) -> Result<(), TransportError> {
        let c = if fn_layer { cmd::SET_FN_KEY } else { cmd::SET_KEY };
        let mut buf = vec![0u8; 512];
        for (i, a) in actions.iter().take(128).enumerate() {
            let b = a.to_bytes();
            buf[i * 4..i * 4 + 4].copy_from_slice(&b);
        }
        self.transport.nx_transfer(c, 512, 0, Some(&buf), true, false, 1500, 3)?;
        Ok(())
    }

    pub fn get_magnetic_rt(&mut self) -> Result<Vec<KeyTrigger>, TransportError> {
        let r = self.transport.nx_transfer(cmd::GET_MAGNETIC_AXIS_RT, 1024, 0, None, true, false, 1500, 3)?;
        let div_rt = if self.rt_precision > 0 { 1000.0 } else { 100.0 };
        let div_act = if self.rt_precision == 2 { 1000.0 } else { 100.0 };
        let mut out = Vec::with_capacity(128);
        for i in 0..128 {
            let t = i * 8;
            let flags = r[t + 1];
            out.push(KeyTrigger {
                axis_type: r[t],
                rapid_trigger: (flags & 1) != 0,
                rampage_mode: (flags & 2) != 0,
                actuation_mm: u16::from_le_bytes([r[t + 2], r[t + 3]]) as f32 / div_act,
                press_rt_mm: u16::from_le_bytes([r[t + 4], r[t + 5]]) as f32 / div_rt,
                release_rt_mm: u16::from_le_bytes([r[t + 6], r[t + 7]]) as f32 / div_rt,
            });
        }
        Ok(out)
    }

    pub fn set_magnetic_rt(&mut self, list: &[KeyTrigger]) -> Result<(), TransportError> {
        let mul_rt = if self.rt_precision > 0 { 1000.0 } else { 100.0 };
        let mul_act = if self.rt_precision == 2 { 1000.0 } else { 100.0 };
        let mut buf = vec![0u8; 1024];
        for (i, item) in list.iter().take(128).enumerate() {
            let t = i * 8;
            buf[t] = item.axis_type;
            buf[t + 1] = u8::from(item.rapid_trigger) | (u8::from(item.rampage_mode) << 1);
            let act = (item.actuation_mm * mul_act).round().max(0.0) as u16;
            let prt = (item.press_rt_mm * mul_rt).round().max(0.0) as u16;
            let rrt = (item.release_rt_mm * mul_rt).round().max(0.0) as u16;
            buf[t + 2..t + 4].copy_from_slice(&act.to_le_bytes());
            buf[t + 4..t + 6].copy_from_slice(&prt.to_le_bytes());
            buf[t + 6..t + 8].copy_from_slice(&rrt.to_le_bytes());
        }
        self.transport.nx_transfer(cmd::SET_MAGNETIC_AXIS_RT, 1024, 0, Some(&buf), true, false, 1500, 3)?;
        Ok(())
    }

    pub fn get_magnetic_status(&mut self, slots: &[u8]) -> Result<Vec<MagneticStatus>, TransportError> {
        let mut out = Vec::with_capacity(slots.len());
        for (chunk_idx, chunk) in slots.chunks(7).enumerate() {
            let mut payload = vec![0u8; chunk.len() * 8];
            for (i, &slot) in chunk.iter().enumerate() {
                payload[i * 8] = slot;
            }
            let addr_start = (chunk_idx * 56) as u16;
            let is_last = (chunk_idx + 1) * 7 >= slots.len();
            let resp = self.transport.nx_transfer(
                cmd::GET_MAGNETIC_AXIS_STATUS,
                payload.len(),
                addr_start,
                Some(&payload),
                is_last,
                true,
                1000,
                1,
            )?;
            for (i, &slot) in chunk.iter().enumerate() {
                let t = i * 8;
                if t + 5 <= resp.len() {
                    out.push(MagneticStatus {
                        slot,
                        cal_status: resp[t],
                        adc_value: u16::from_le_bytes([resp[t + 1], resp[t + 2]]),
                        stroke_raw: u16::from_le_bytes([resp[t + 3], resp[t + 4]]),
                    });
                }
            }
        }
        Ok(out)
    }

    pub fn get_macros(&mut self) -> Result<Vec<MacroEntry>, TransportError> {
        let idx_tbl = self.transport.nx_transfer(cmd::GET_MACRO, 400, 0, None, true, false, 1000, 3)?;
        let mut out = Vec::new();
        for id in 0..100u8 {
            let o = id as usize * 4;
            let offset = u32::from_le_bytes([idx_tbl[o], idx_tbl[o + 1], idx_tbl[o + 2], idx_tbl[o + 3]]);
            if offset == 0 || offset > 65000 {
                continue;
            }
            let hdr = self.transport.nx_transfer(cmd::GET_MACRO, 4, offset as u16, None, true, false, 1000, 3)?;
            let count = (u16::from_le_bytes([hdr[0], hdr[1]]) / 2) as usize;
            let mut actions = Vec::new();
            if count > 0 && count <= 512 {
                let raw = self.transport.nx_transfer(cmd::GET_MACRO, count * 4, (offset + 4) as u16, None, true, false, 1500, 3)?;
                for i in 0..count {
                    let t = i * 4;
                    let delay_ms = u16::from_le_bytes([raw[t], raw[t + 1]]);
                    let key_code = raw[t + 2];
                    let flags = raw[t + 3];
                    actions.push(MacroAction {
                        is_press: (flags & 0x80) != 0,
                        action_type: (flags >> 4) & 7,
                        key_code,
                        delay_ms,
                    });
                }
            }
            out.push(MacroEntry {
                macro_id: id,
                name: format!("Макрос {}", id + 1),
                actions,
            });
        }
        Ok(out)
    }

    pub fn set_macros(&mut self, macros: &[MacroEntry]) -> Result<(), TransportError> {
        let mut idx_tbl = vec![0u8; 400];
        let mut payload = Vec::new();
        let mut offset: u32 = 400;
        for m in macros {
            if m.macro_id >= 100 || m.actions.is_empty() {
                continue;
            }
            let u = m.macro_id as usize * 4;
            idx_tbl[u..u + 4].copy_from_slice(&offset.to_le_bytes());
            let len_x2 = (m.actions.len() * 2) as u16;
            payload.extend_from_slice(&len_x2.to_le_bytes());
            payload.extend_from_slice(&[0, 0]);
            for act in &m.actions {
                payload.extend_from_slice(&act.delay_ms.to_le_bytes());
                payload.push(act.key_code);
                let flag = if act.action_type == 1 || act.action_type == 2 {
                    if act.is_press { 144 } else { 16 }
                } else if act.is_press {
                    176
                } else {
                    48
                };
                payload.push(flag);
            }
            offset += 4 + (m.actions.len() as u32) * 4;
        }
        self.transport.nx_transfer(cmd::SET_MACRO, 400, 0, Some(&idx_tbl), false, false, 1000, 3)?;
        if !payload.is_empty() {
            self.transport.nx_transfer(cmd::SET_MACRO, payload.len(), 400, Some(&payload), true, false, 1500, 3)?;
        }
        Ok(())
    }

    pub fn get_dks(&mut self) -> Result<Vec<DksEntry>, TransportError> {
        let raw = self.transport.nx_transfer(cmd::GET_MAGNETIC_AXIS_DKS_DATA, 1024, 0, None, true, false, 1500, 3)?;
        let mut out = Vec::new();
        for idx in 0..64u8 {
            let t = idx as usize * 16;
            if raw[t] == 0 && raw[t + 1] == 0 && raw[t + 2] == 0 && raw[t + 3] == 0 {
                continue;
            }
            let mut states = [[0u8; 4]; 4];
            for st in 0..4 {
                let b = raw[t + 12 + st];
                let single = b & 0x0F;
                let hold = (b >> 4) & 0x0F;
                for a in 0..4 {
                    states[a][st] = if (single & (1 << a)) != 0 {
                        1
                    } else if (hold & (1 << a)) != 0 {
                        2
                    } else {
                        0
                    };
                }
            }
            out.push(DksEntry {
                index: idx,
                make1: raw[t],
                make2: raw[t + 1],
                break1: raw[t + 2],
                break2: raw[t + 3],
                actions: [raw[t + 5], raw[t + 7], raw[t + 9], raw[t + 11]],
                states,
            });
        }
        Ok(out)
    }

    pub fn set_dks(&mut self, list: &[DksEntry]) -> Result<(), TransportError> {
        let mut buf = vec![0u8; 1024];
        for e in list {
            if e.index >= 64 { continue; }
            let t = e.index as usize * 16;
            buf[t] = e.make1;
            buf[t + 1] = e.make2;
            buf[t + 2] = e.break1;
            buf[t + 3] = e.break2;
            buf[t + 5] = e.actions[0];
            buf[t + 7] = e.actions[1];
            buf[t + 9] = e.actions[2];
            buf[t + 11] = e.actions[3];
            for st in 0..4 {
                let mut single = 0u8;
                let mut hold = 0u8;
                for a in 0..4 {
                    match e.states[a][st] {
                        1 => single |= 1 << a,
                        2 => hold |= 1 << a,
                        _ => {}
                    }
                }
                buf[t + 12 + st] = single | (hold << 4);
            }
        }
        self.transport.nx_transfer(cmd::SET_MAGNETIC_AXIS_DKS_DATA, 1024, 0, Some(&buf), true, false, 1500, 3)?;
        Ok(())
    }

    pub fn set_profile(&mut self, profile: u8) -> Result<(), TransportError> {
        let hdr = [0xAA, cmd::SET_PROFILE, profile, 0, 0, 0, 1, 0];
        self.transport.nx_custom_header(&hdr, 1, 2000)?;
        Ok(())
    }

    pub fn calibration_v2(&mut self, start: bool) -> Result<(), TransportError> {
        let c = if start { cmd::SET_CALIBRATION_ON_V2 } else { cmd::SET_CALIBRATION_OFF_V2 };
        let hdr = [0xAA, c, 0, 0, 0, 0, 0, 0];
        self.transport.nx_custom_header(&hdr, 24, 2000)?;
        Ok(())
    }

    pub fn factory_reset(&mut self, kind: ResetType) -> Result<(), TransportError> {
        let mut pkt = [0u8; 64];
        pkt[0] = 0xAA;
        pkt[1] = cmd::SET_FACTORY_RESET;
        pkt[2] = kind as u8;
        pkt[6] = 1;
        self.transport.send_raw_no_reply(&pkt)
    }
}

