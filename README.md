**English** | [Русский](README.ru.md)

# AJAZZ AK820MAX Magnetic (Hall Effect) Linux Driver & Configurator

Native Rust driver, CLI (ak820ctl), and GPU GUI (ak820-gui) for the AJAZZ AK820MAX Magnetic / HE keyboard (0c45:80b1) on Linux. Supports Rapid Trigger, DKS, SOCD, 8KHz.

## Supported Devices
- USB HID: 0c45:80b1 (Usage Page 0xFF68)

## Installation
- **Arch Linux:** Download `ak820max-0.2.1-1-x86_64.pkg.tar.zst` from Releases and run `sudo pacman -U ak820max-*.pkg.tar.zst`
- **Any Linux (Ubuntu/Debian/Fedora/SteamOS):** Download `ak820max-linux-x86_64.tar.gz` from Releases, extract and run `sudo ./install.sh`
- **Build:** `cargo build --release --locked`

## License
MIT License (c) 2026 xnstk
