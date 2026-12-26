**English** | [Русский](README.ru.md)

# AJAZZ AK820MAX Magnetic (Hall Effect) Linux Driver & Configurator

Native Rust driver, CLI (`ak820ctl`), profile compiler, and GPU GUI (`ak820-gui`) for the **AJAZZ AK820MAX Magnetic / HE** keyboard (`0c45:80b1`) on Linux (Wayland / Hyprland / X11) — no browser, no WebKit, no `libusb`, no Wine.

## Supported Device
- **USB HID:** `0c45:80b1` (`Usage Page 0xFF68`, tested on firmware `v1.11`)

## Features
- **Hall Effect / Magnetic Switches:** per-key actuation, **Rapid Trigger (RT)**, **DKS**, **SOCD**, **RS**, **MT**, **TGL**, calibration, live switch travel (`0x68`)
- **8K Hz Polling** (`1K-8K Hz`), 82-key matrix, Main/Fn layers, macro editor, RGB & per-key LED
- **GPU GUI (`ak820-gui`):** `eframe/egui` (Wayland + X11), HSV wheel, SVG icons, XDG Desktop Portal picker
- **CLI (`ak820ctl`):** `info`, `settings`, `led`, `key-led`, `trigger`, `keymap`, `remap`, `live`, `calibrate`, `compile`, `apply`, `convert`, `profile`, `reset`
- **Dual Profile Format:** native compiled `.conf` (`AK820BN1`) + AJAZZ web driver `.json`

## Install
- **Arch Linux:** `sudo pacman -U ak820max-*.pkg.tar.zst` (from Releases)
- **Any Linux:** extract `ak820max-linux-x86_64.tar.gz` and run `sudo ./install.sh`
- **Build:** `cargo build --release --locked`

> MIT License. Tested on real hardware (`0c45:80b1`, firmware `v1.11`).
