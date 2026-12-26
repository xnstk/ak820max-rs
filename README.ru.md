[English](README.md) | **Русский**

# AJAZZ AK820MAX Linux Driver & Configurator (Rust)

Нативный открытый конфигуратор, CLI-утилита и мини-компилятор профилей под Linux (Wayland / Hyprland / X11) для магнитной клавиатуры **AJAZZ AK820MAX Magnetic** (`0c45:80b1`).

> **Disclaimer:** проект создан в формате **вайбкодинга (vibecoding)** совместно с AI в ходе реверс-инжиниринга USB HID-протокола и отлажен на реальном железе (`0c45:80b1`, прошивка `v1.11`). Распространяется «как есть» под лицензией **MIT**.

## Что сделано

- **Реверс-инжиниринг протокола `0c45:80b1` (`Usage Page 0xFF68`):**
  64-байтный транспорт `0xAA`/`0x55` напрямую поверх `/dev/hidraw*` (нарезка по 56 байт, ретраи, `poll`), матрица 82 клавиш, слои Main/Fn, RGB-режимы, магнитные триггеры, DKS/SOCD/RS/MT/TGL, макросы, калибровка и live-ход свитчей (`0x68`).
- **`ak820-proto`** — чистая Rust-библиотека (без `libusb`, без браузера и WebKit).
- **`ak820ctl`** — CLI (`info`, `settings`, `led`, `key-led`, `trigger`, `keymap`, `remap`, `live`, `calibrate`, `compile`, `apply`, `convert`, `profile`, `reset`).
- **`ak820-gui`** — нативный GPU-GUI на `eframe`/`egui` (Wayland + X11) с SVG-иконками, HSV-колесом, живым ходом свитчей, калибровкой, редактором макросов и частотой опроса `1K–8K Hz`.
- **Двойной формат конфигов + мини-компилятор:**
  - `.conf` (`AK820BN1`) — скомпилированные 64-байтные HID-пакеты, применяются напрямую без прослоек (точно хранят монохромные цвета, RT и бинды).
  - `.json` — официальный формат веб-драйвера AJAZZ через прослойку для обратной совместимости.
  - Модальное окно выбора формата при экспорте + нативный XDG Desktop Portal диалог выбора файлов.
- **Пакет для Arch Linux (`packaging/arch/PKGBUILD`):** системные `udev`-правила, логотип и `.desktop`-ярлык.

## Установка на Arch Linux / EndeavourOS

### Из готового релиза (`pacman`)
Скачай `ak820max-*.pkg.tar.zst` со страницы **Releases** и установи:
```fish
sudo pacman -U ak820max-*.pkg.tar.zst
```

### Сборка из исходников
```fish
git clone https://github.com/xnstk/ak820max-rs.git
cd ak820max-rs
tar --exclude=target --exclude=.git --transform="s,^.,ak820max-0.2.0," -czf packaging/arch/ak820max-0.2.0.tar.gz .
cd packaging/arch
makepkg -si
```

## Примеры CLI (`ak820ctl`)
```fish
ak820ctl info
ak820ctl led --mode 15 --rgb 255,0,164 --bri 6
ak820ctl trigger W,A,S,D --act 0.40 --rt true --press 0.10 --release 0.10
ak820ctl live W,A,S,D,Space
ak820ctl compile profile.json my.conf
ak820ctl apply my.conf
```

## Лицензия
[MIT](LICENSE)
