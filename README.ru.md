[English](README.md) | **Русский**

# Драйвер и конфигуратор AJAZZ AK820MAX Magnetic для Linux (ak820ctl + ak820-gui)

Нативный драйвер, CLI и GPU-GUI для магнитной клавиатуры AJAZZ AK820MAX (Hall Effect, 0c45:80b1) под Linux. Поддержка Rapid Trigger, DKS, SOCD, 8KHz.

## Поддерживаемые устройства
- USB HID: 0c45:80b1 (Usage Page 0xFF68)

## Установка
- **Arch Linux:** Скачайте `ak820max-0.2.1-1-x86_64.pkg.tar.zst` из Releases и выполните `sudo pacman -U ak820max-*.pkg.tar.zst`
- **Любой Linux (Ubuntu/Debian/Fedora/SteamOS):** Скачайте `ak820max-linux-x86_64.tar.gz` из Releases, распакуйте и выполните `sudo ./install.sh`
- **Сборка из исходников:** `cargo build --release --locked`

## Лицензия
MIT License (c) 2026 xnstk
