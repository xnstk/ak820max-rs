use ak820_proto::{
    find_key, Ak820Config, Ak820Device, CompiledProfile, KeyAction, OfficialProfileFile,
    ResetType, KEY_LAYOUT,
};
use clap::{Parser, Subcommand};
use std::io::Write;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "ak820ctl", about = "Native Linux CLI controller for AJAZZ AK820MAX (0c45:80b1)")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Info,
    Settings {
        #[arg(long)] rate: Option<u16>,
        #[arg(long)] top_dz: Option<f32>,
        #[arg(long)] bot_dz: Option<f32>,
        #[arg(long)] sleep: Option<u8>,
        #[arg(long)] stability: Option<bool>,
        #[arg(long)] autocal: Option<bool>,
        #[arg(long)] nkro: Option<bool>,
        #[arg(long)] mac: bool,
        #[arg(long)] win: bool,
    },
    Led {
        #[arg(long)] mode: Option<u8>,
        #[arg(long)] rgb: Option<String>,
        #[arg(long)] bri: Option<u8>,
        #[arg(long)] spd: Option<u8>,
        #[arg(long)] dir: Option<u8>,
        #[arg(long)] color_mode: Option<u8>,
    },
    KeyLed {
        key: String,
        rgb: String,
    },
    Trigger {
        #[arg(default_value = "W,A,S,D,Space")]
        keys: String,
        #[arg(long)] act: Option<f32>,
        #[arg(long)] rt: Option<bool>,
        #[arg(long)] press: Option<f32>,
        #[arg(long)] release: Option<f32>,
        #[arg(long)] rampage: Option<bool>,
        #[arg(long)] axis: Option<u8>,
    },
    Keymap {
        #[arg(long)] r#fn: bool,
    },
    Remap {
        key: String,
        target: String,
        #[arg(long)] r#fn: bool,
    },
    Live {
        #[arg(default_value = "W,A,S,D,Space")]
        keys: String,
    },
    Calibrate {
        action: String,
    },
    Profile {
        action: String,
        path: String,
    },
    Compile {
        input: String,
        output: String,
    },
    Apply {
        path: String,
    },
    Convert {
        input: String,
        output: String,
    },
    Reset {
        #[arg(default_value = "all")]
        what: String,
    },
}

fn parse_rgb(s: &str) -> Result<[u8; 3], String> {
    let parts: Vec<u8> = s
        .split(",")
        .map(|p| p.trim().parse::<u8>().map_err(|_| format!("Invalid RGB byte: {p}")))
        .collect::<Result<_, _>>()?;
    if parts.len() != 3 {
        return Err("Expected R,G,B".into());
    }
    Ok([parts[0], parts[1], parts[2]])
}

fn resolve_slots(expr: &str) -> Vec<(String, u8)> {
    if expr.eq_ignore_ascii_case("all") {
        return KEY_LAYOUT.iter().map(|k| (k.name.to_string(), k.slot)).collect();
    }
    expr.split(",")
        .filter_map(|tok| find_key(tok.trim()).map(|k| (k.name.to_string(), k.slot)))
        .collect()
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let mut dev = Ak820Device::open()?;

    match cli.cmd {
        Cmd::Info => {
            let info = dev.get_device_info()?;
            let st = dev.get_settings()?;
            let led = dev.get_led_effect()?;
            println!("Device:       {}", dev.transport.path.display());
            println!("VID/PID:      {:04X}:{:04X}", info.vid, info.pid);
            println!("Firmware:     {}", info.fw_version);
            println!("Macro space:  {} bytes", info.macro_space);
            println!("Polling rate: {} Hz (idx={})", st.report_rate_hz(), st.report_rate_idx);
            println!("OS mode:      {}", if st.system_mode == 1 { "Mac" } else { "Win" });
            println!("Deadzones:    top={:.2} mm, bottom={:.2} mm", st.top_dead_zone, st.bottom_dead_zone);
            println!("Sleep/Delay:  {} min / delay={} / stability={} / autocal={} / nkro={}",
                st.sleep_time, st.key_delay, st.stability_mode, st.auto_calibration, st.nkro);
            println!("LED Effect:   mode={} rgb=({},{},{}) colorMode={} bri={} spd={} dir={}",
                led.mode, led.red, led.green, led.blue, led.color_mode, led.brightness, led.speed, led.direction);
        }
        Cmd::Settings { rate, top_dz, bot_dz, sleep, stability, autocal, nkro, mac, win } => {
            let mut st = dev.get_settings()?;
            let mut changed = false;
            if let Some(hz) = rate {
                if !st.set_report_rate_hz(hz) {
                    return Err("Supported rates: 125, 250, 500, 1000, 2000, 4000, 8000".into());
                }
                changed = true;
            }
            if let Some(v) = top_dz { st.top_dead_zone = v; changed = true; }
            if let Some(v) = bot_dz { st.bottom_dead_zone = v; changed = true; }
            if let Some(v) = sleep { st.sleep_time = v; changed = true; }
            if let Some(v) = stability { st.stability_mode = v; changed = true; }
            if let Some(v) = autocal { st.auto_calibration = v; changed = true; }
            if let Some(v) = nkro { st.nkro = v; changed = true; }
            if mac { st.system_mode = 1; changed = true; }
            if win { st.system_mode = 0; changed = true; }
            if changed {
                dev.set_settings(&st)?;
                println!("Settings saved.");
            }
            println!("rate={}Hz topDZ={:.2}mm botDZ={:.2}mm sleep={} stability={} autocal={} nkro={}",
                st.report_rate_hz(), st.top_dead_zone, st.bottom_dead_zone,
                st.sleep_time, st.stability_mode, st.auto_calibration, st.nkro);
        }
        Cmd::Led { mode, rgb, bri, spd, dir, color_mode } => {
            let mut led = dev.get_led_effect()?;
            let mut changed = false;
            if let Some(m) = mode { led.mode = m; changed = true; }
            if let Some(s) = rgb {
                let c = parse_rgb(&s)?;
                led.red = c[0]; led.green = c[1]; led.blue = c[2];
                led.color_mode = 0;
                changed = true;
            }
            if let Some(v) = bri { led.brightness = v; changed = true; }
            if let Some(v) = spd { led.speed = v; changed = true; }
            if let Some(v) = dir { led.direction = v; changed = true; }
            if let Some(v) = color_mode { led.color_mode = v; changed = true; }
            if changed {
                dev.set_led_effect(&led)?;
                println!("LED effect updated.");
            }
            println!("mode={} rgb=({},{},{}) colorMode={} bri={} spd={} dir={}",
                led.mode, led.red, led.green, led.blue, led.color_mode, led.brightness, led.speed, led.direction);
        }
        Cmd::KeyLed { key, rgb } => {
            let c = parse_rgb(&rgb)?;
            let mut leds = dev.get_custom_led()?;
            let targets = resolve_slots(&key);
            if targets.is_empty() { return Err("Unknown key".into()); }
            for (_, slot) in &targets {
                leds[*slot as usize] = c;
            }
            dev.set_custom_led(&leds)?;
            let mut eff = dev.get_led_effect()?;
            eff.mode = 128;
            dev.set_led_effect(&eff)?;
            println!("Updated custom RGB for {} key(s).", targets.len());
        }
        Cmd::Trigger { keys, act, rt, press, release, rampage, axis } => {
            let targets = resolve_slots(&keys);
            if targets.is_empty() { return Err("No matching keys".into()); }
            let mut table = dev.get_magnetic_rt()?;
            let changed = act.is_some() || rt.is_some() || press.is_some() || release.is_some() || rampage.is_some() || axis.is_some();
            if changed {
                for (_, slot) in &targets {
                    let t = &mut table[*slot as usize];
                    if let Some(v) = act { t.actuation_mm = v; }
                    if let Some(v) = rt { t.rapid_trigger = v; }
                    if let Some(v) = press { t.press_rt_mm = v; }
                    if let Some(v) = release { t.release_rt_mm = v; }
                    if let Some(v) = rampage { t.rampage_mode = v; }
                    if let Some(v) = axis { t.axis_type = v; }
                }
                dev.set_magnetic_rt(&table)?;
                println!("Updated {} key(s).", targets.len());
            }
            for (name, slot) in targets.iter().take(20) {
                let t = table[*slot as usize];
                println!("{name:<7} (slot {:3}): act={:.2}mm RT={:<5} press={:.2}mm rel={:.2}mm rampage={} axis={}",
                    slot, t.actuation_mm, t.rapid_trigger, t.press_rt_mm, t.release_rt_mm, t.rampage_mode, t.axis_type);
            }
        }
        Cmd::Keymap { r#fn } => {
            let map = dev.get_keys(r#fn)?;
            for k in KEY_LAYOUT {
                let act = map[k.slot as usize];
                println!("{:<7} (slot {:3}): {}", k.name, k.slot, act.describe());
            }
        }
        Cmd::Remap { key, target, r#fn } => {
            let src = find_key(&key).ok_or("Unknown source key")?;
            let new_act = if target.eq_ignore_ascii_case("disable") || target == "0" {
                KeyAction::keyboard(0)
            } else if target.eq_ignore_ascii_case("default") {
                KeyAction::default()
            } else if let Some(dst) = find_key(&target) {
                KeyAction::keyboard(dst.hid)
            } else if let Ok(hid) = target.parse::<u8>() {
                KeyAction::keyboard(hid)
            } else {
                return Err("Target must be key name, HID code, disable, or default".into());
            };
            let mut map = dev.get_keys(r#fn)?;
            map[src.slot as usize] = new_act;
            dev.set_keys(&map, r#fn)?;
            println!("Remapped {} (slot {}) -> {}", src.name, src.slot, new_act.describe());
        }
        Cmd::Live { keys } => {
            let targets = resolve_slots(&keys);
            if targets.is_empty() { return Err("No matching keys".into()); }
            let slots: Vec<u8> = targets.iter().map(|(_, s)| *s).collect();
            let esc = 27 as char;
            loop {
                let status = dev.get_magnetic_status(&slots)?;
                print!("{esc}[2J{esc}[H");
                println!("AK820MAX Live Travel Monitor (Ctrl+C to exit)");
                for ((name, _), st) in targets.iter().zip(status.iter()) {
                    let mm = st.stroke_raw as f32 / 100.0;
                    let bars = ((mm / 3.30) * 30.0).round().clamp(0.0, 30.0) as usize;
                    let fill = "#".repeat(bars);
                    let empty = ".".repeat(30 - bars);
                    println!("{name:<7} [{fill}{empty}] {mm:.2} mm (adc={})", st.adc_value);
                }
                std::io::stdout().flush()?;
                std::thread::sleep(Duration::from_millis(25));
            }
        }
        Cmd::Calibrate { action } => match action.as_str() {
            "start" => { dev.calibration_v2(true)?; println!("Calibration started."); }
            "stop" => { dev.calibration_v2(false)?; println!("Calibration stopped."); }
            "clear" => { dev.factory_reset(ResetType::ClearCalibration)?; println!("Calibration cleared."); }
            _ => return Err("Use: start | stop | clear".into()),
        },
        Cmd::Profile { action, path } => {
            let p = std::path::Path::new(&path);
            match action.as_str() {
                "import" => {
                    let cfg = Ak820Config::from_json_file(p)?;
                    let compiled = CompiledProfile::compile(&cfg, dev.rt_precision);
                    compiled.apply(&mut dev)?;
                    println!("Compiled & applied profile from {}", p.display());
                }
                "export" => {
                    let info = dev.get_device_info().ok();
                    let st = dev.get_settings()?;
                    let mk = dev.get_keys(false)?;
                    let fk = dev.get_keys(true)?;
                    let led = dev.get_led_effect()?;
                    let cled = dev.get_custom_led()?;
                    let rt = dev.get_magnetic_rt()?;
                    let mac = dev.get_macros().unwrap_or_default();
                    let dks = dev.get_dks().unwrap_or_default();
                    let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("profile");
                    let pf = OfficialProfileFile::from_hardware_state(name, info.as_ref(), &st, &mk, &fk, &led, &cled, &rt, &mac, &dks);
                    pf.save_file(p)?;
                    println!("Exported profile to {}", p.display());
                }
                _ => return Err("Use: import | export".into()),
            }
        }
        Cmd::Compile { input, output } => {
            let cfg = Ak820Config::from_json_file(std::path::Path::new(&input))?;
            let compiled = CompiledProfile::compile(&cfg, dev.rt_precision);
            compiled.save_file(std::path::Path::new(&output))?;
            println!("Compiled {} -> {} ({} packets, LED mode={} colorMode={} rgb={:?} bri={})",
                input, output, compiled.packets.len(), cfg.led.mode, cfg.led.color_mode, cfg.led.rgb, cfg.led.brightness);
        }
        Cmd::Apply { path } => {
            let p = std::path::Path::new(&path);
            let raw = std::fs::read(p)?;
            if raw.len() >= 8 && &raw[..8] == b"AK820BN1" {
                let compiled = CompiledProfile::from_bytes(&raw)?;
                compiled.apply(&mut dev)?;
                println!("Applied compiled .conf directly ({} packets)", compiled.packets.len());
            } else {
                let cfg = Ak820Config::from_json_file(p)?;
                let compiled = CompiledProfile::compile(&cfg, dev.rt_precision);
                compiled.apply(&mut dev)?;
                println!("Compiled & applied {} ({} packets)", p.display(), compiled.packets.len());
            }
        }
        Cmd::Convert { input, output } => {
            let cfg = Ak820Config::from_json_file(std::path::Path::new(&input))?;
            std::fs::write(&output, serde_json::to_string_pretty(&cfg)?)?;
            println!("Converted {} -> {}", input, output);
        }
        Cmd::Reset { what } => {
            let kind = match what.as_str() {
                "keys" => ResetType::Keys,
                "lighting" => ResetType::Lighting,
                "macro" => ResetType::Macro,
                "cal" => ResetType::ClearCalibration,
                "all" => ResetType::All,
                _ => return Err("Use: keys | lighting | macro | cal | all".into()),
            };
            dev.factory_reset(kind)?;
            println!("Reset sent ({what}).");
        }
    }
    Ok(())
}

