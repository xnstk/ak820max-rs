#[derive(Debug, Clone, Copy)]
pub struct KeyDef {
    pub slot: u8,
    pub hid: u8,
    pub name: &'static str,
    pub row: u8,
    pub width_u: f32,
    pub gap_u: f32,
}

pub const KEY_LAYOUT: &[KeyDef] = &[
    KeyDef { slot: 0, hid: 41, name: "Esc", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 1, hid: 58, name: "F1", row: 0, width_u: 1.0, gap_u: 0.5 },
    KeyDef { slot: 2, hid: 59, name: "F2", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 3, hid: 60, name: "F3", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 4, hid: 61, name: "F4", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 5, hid: 62, name: "F5", row: 0, width_u: 1.0, gap_u: 0.5 },
    KeyDef { slot: 6, hid: 63, name: "F6", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 7, hid: 64, name: "F7", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 8, hid: 65, name: "F8", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 9, hid: 66, name: "F9", row: 0, width_u: 1.0, gap_u: 0.5 },
    KeyDef { slot: 10, hid: 67, name: "F10", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 11, hid: 68, name: "F11", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 12, hid: 69, name: "F12", row: 0, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 106, hid: 76, name: "Delete", row: 0, width_u: 1.0, gap_u: 0.25 },

    KeyDef { slot: 16, hid: 53, name: "` ~", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 17, hid: 30, name: "1 !", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 18, hid: 31, name: "2 @", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 19, hid: 32, name: "3 #", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 20, hid: 33, name: "4 $", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 21, hid: 34, name: "5 %", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 22, hid: 35, name: "6 ^", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 23, hid: 36, name: "7 &", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 24, hid: 37, name: "8 *", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 25, hid: 38, name: "9 (", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 26, hid: 39, name: "0 )", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 27, hid: 45, name: "- _", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 28, hid: 46, name: "= +", row: 1, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 92, hid: 42, name: "Backspace", row: 1, width_u: 2.0, gap_u: 0.0 },
    KeyDef { slot: 104, hid: 74, name: "Home", row: 1, width_u: 1.0, gap_u: 0.25 },

    KeyDef { slot: 32, hid: 43, name: "Tab", row: 2, width_u: 1.5, gap_u: 0.0 },
    KeyDef { slot: 33, hid: 20, name: "Q", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 34, hid: 26, name: "W", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 35, hid: 8, name: "E", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 36, hid: 21, name: "R", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 37, hid: 23, name: "T", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 38, hid: 28, name: "Y", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 39, hid: 24, name: "U", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 40, hid: 12, name: "I", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 41, hid: 18, name: "O", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 42, hid: 19, name: "P", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 43, hid: 47, name: "[ {", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 44, hid: 48, name: "] }", row: 2, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 60, hid: 49, name: "\x5c |", row: 2, width_u: 1.5, gap_u: 0.0 },
    KeyDef { slot: 105, hid: 75, name: "PgUp", row: 2, width_u: 1.0, gap_u: 0.25 },

    KeyDef { slot: 48, hid: 57, name: "Caps", row: 3, width_u: 1.75, gap_u: 0.0 },
    KeyDef { slot: 49, hid: 4, name: "A", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 50, hid: 22, name: "S", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 51, hid: 7, name: "D", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 52, hid: 9, name: "F", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 53, hid: 10, name: "G", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 54, hid: 11, name: "H", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 55, hid: 13, name: "J", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 56, hid: 14, name: "K", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 57, hid: 15, name: "L", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 58, hid: 51, name: "; :", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 59, hid: 52, name: "' \x22", row: 3, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 76, hid: 40, name: "Enter", row: 3, width_u: 2.25, gap_u: 0.0 },
    KeyDef { slot: 108, hid: 78, name: "PgDn", row: 3, width_u: 1.0, gap_u: 0.25 },

    KeyDef { slot: 64, hid: 225, name: "L-Shift", row: 4, width_u: 2.25, gap_u: 0.0 },
    KeyDef { slot: 65, hid: 29, name: "Z", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 66, hid: 27, name: "X", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 67, hid: 6, name: "C", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 68, hid: 25, name: "V", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 69, hid: 5, name: "B", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 70, hid: 17, name: "N", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 71, hid: 16, name: "M", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 72, hid: 54, name: ", <", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 73, hid: 55, name: ". >", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 74, hid: 56, name: "/ ?", row: 4, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 75, hid: 229, name: "R-Shift", row: 4, width_u: 1.75, gap_u: 0.0 },
    KeyDef { slot: 90, hid: 82, name: "↑", row: 4, width_u: 1.0, gap_u: 0.15 },
    KeyDef { slot: 107, hid: 77, name: "End", row: 4, width_u: 1.0, gap_u: 0.1 },

    KeyDef { slot: 80, hid: 224, name: "L-Ctrl", row: 5, width_u: 1.25, gap_u: 0.0 },
    KeyDef { slot: 81, hid: 227, name: "L-Win", row: 5, width_u: 1.25, gap_u: 0.0 },
    KeyDef { slot: 82, hid: 226, name: "L-Alt", row: 5, width_u: 1.25, gap_u: 0.0 },
    KeyDef { slot: 83, hid: 44, name: "Spacebar", row: 5, width_u: 6.25, gap_u: 0.0 },
    KeyDef { slot: 84, hid: 230, name: "R-Alt", row: 5, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 85, hid: 0, name: "Fn", row: 5, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 87, hid: 228, name: "R-Ctrl", row: 5, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 88, hid: 80, name: "←", row: 5, width_u: 1.0, gap_u: 0.25 },
    KeyDef { slot: 89, hid: 81, name: "↓", row: 5, width_u: 1.0, gap_u: 0.0 },
    KeyDef { slot: 91, hid: 79, name: "→", row: 5, width_u: 1.0, gap_u: 0.0 },
];

pub const BASIC_PALETTE: &[(&'static str, u8)] = &[
    ("A", 4), ("B", 5), ("C", 6), ("D", 7), ("E", 8), ("F", 9), ("G", 10), ("H", 11),
    ("I", 12), ("J", 13), ("K", 14), ("L", 15), ("M", 16), ("N", 17), ("O", 18), ("P", 19),
    ("Q", 20), ("R", 21), ("S", 22), ("T", 23), ("U", 24), ("V", 25), ("W", 26), ("X", 27),
    ("Y", 28), ("Z", 29),
    ("1 !", 30), ("2 @", 31), ("3 #", 32), ("4 $", 33), ("5 %", 34), ("6 ^", 35), ("7 &", 36),
    ("8 *", 37), ("9 (", 38), ("0 )", 39), ("- _", 45), ("= +", 46), ("[ {", 47), ("] }", 48),
    ("\x5c |", 49), ("; :", 51), ("' \x22", 52), ("` ~", 53), (", <", 54), (". >", 55), ("/ ?", 56),
    ("Esc", 41), ("Tab", 43), ("Caps", 57), ("L-Shift", 225), ("R-Shift", 229),
    ("L-Ctrl", 224), ("R-Ctrl", 228), ("L-Win", 227), ("R-Win", 231), ("L-Alt", 226), ("R-Alt", 230),
    ("Space", 44), ("Enter", 40), ("Backspace", 42),
];

pub const EXTENDED_PALETTE: &[(&'static str, u8)] = &[
    ("F1", 58), ("F2", 59), ("F3", 60), ("F4", 61), ("F5", 62), ("F6", 63),
    ("F7", 64), ("F8", 65), ("F9", 66), ("F10", 67), ("F11", 68), ("F12", 69),
    ("F13", 104), ("F14", 105), ("F15", 106), ("F16", 107), ("F17", 108), ("F18", 109),
    ("PrtSc", 70), ("ScrLk", 71), ("Pause", 72), ("Insert", 73), ("Delete", 76),
    ("Home", 74), ("End", 77), ("PgUp", 75), ("PgDn", 78), ("Menu", 101),
    ("↑", 82), ("↓", 81), ("←", 80), ("→", 79),
    ("NumLock", 83), ("Pad /", 84), ("Pad *", 85), ("Pad -", 86), ("Pad +", 87), ("Pad Enter", 88),
    ("Pad 1", 89), ("Pad 2", 90), ("Pad 3", 91), ("Pad 4", 92), ("Pad 5", 93),
    ("Pad 6", 94), ("Pad 7", 95), ("Pad 8", 96), ("Pad 9", 97), ("Pad 0", 98), ("Pad .", 99),
];

pub struct SpecialActionDef {
    pub label: &'static str,
    pub action: KeyAction,
}

pub const SPECIAL_PALETTE: &[SpecialActionDef] = &[
    SpecialActionDef { label: "ЛКМ", action: KeyAction { page_type: 1, p1: 1, p2: 1, p3: 0 } },
    SpecialActionDef { label: "ПКМ", action: KeyAction { page_type: 1, p1: 1, p2: 2, p3: 0 } },
    SpecialActionDef { label: "СКМ", action: KeyAction { page_type: 1, p1: 1, p2: 4, p3: 0 } },
    SpecialActionDef { label: "Мышь Назад", action: KeyAction { page_type: 1, p1: 1, p2: 8, p3: 0 } },
    SpecialActionDef { label: "Мышь Вперёд", action: KeyAction { page_type: 1, p1: 1, p2: 16, p3: 0 } },
    SpecialActionDef { label: "Колесо ↑", action: KeyAction { page_type: 1, p1: 3, p2: 1, p3: 0 } },
    SpecialActionDef { label: "Колесо ↓", action: KeyAction { page_type: 1, p1: 3, p2: 255, p3: 0 } },
    SpecialActionDef { label: "Плей/Пауза", action: KeyAction { page_type: 3, p1: 0xCD, p2: 0x00, p3: 0 } },
    SpecialActionDef { label: "След. трек", action: KeyAction { page_type: 3, p1: 0xB5, p2: 0x00, p3: 0 } },
    SpecialActionDef { label: "Пред. трек", action: KeyAction { page_type: 3, p1: 0xB6, p2: 0x00, p3: 0 } },
    SpecialActionDef { label: "Стоп", action: KeyAction { page_type: 3, p1: 0xB7, p2: 0x00, p3: 0 } },
    SpecialActionDef { label: "Громк. +", action: KeyAction { page_type: 3, p1: 0xE9, p2: 0x00, p3: 0 } },
    SpecialActionDef { label: "Громк. -", action: KeyAction { page_type: 3, p1: 0xEA, p2: 0x00, p3: 0 } },
    SpecialActionDef { label: "Без звука", action: KeyAction { page_type: 3, p1: 0xE2, p2: 0x00, p3: 0 } },
    SpecialActionDef { label: "Медиа", action: KeyAction { page_type: 3, p1: 0x83, p2: 0x01, p3: 0 } },
    SpecialActionDef { label: "Калькулятор", action: KeyAction { page_type: 3, p1: 0x92, p2: 0x01, p3: 0 } },
    SpecialActionDef { label: "Почта", action: KeyAction { page_type: 3, p1: 0x8A, p2: 0x01, p3: 0 } },
    SpecialActionDef { label: "Мой ПК", action: KeyAction { page_type: 3, p1: 0x94, p2: 0x01, p3: 0 } },
    SpecialActionDef { label: "Браузер", action: KeyAction { page_type: 3, p1: 0x23, p2: 0x02, p3: 0 } },
    SpecialActionDef { label: "Свет режим", action: KeyAction { page_type: 13, p1: 0, p2: 0, p3: 11 } },
    SpecialActionDef { label: "Свет цвет", action: KeyAction { page_type: 13, p1: 0, p2: 0, p3: 12 } },
    SpecialActionDef { label: "Яркость +", action: KeyAction { page_type: 13, p1: 0, p2: 0, p3: 13 } },
    SpecialActionDef { label: "Яркость -", action: KeyAction { page_type: 13, p1: 0, p2: 0, p3: 14 } },
];

pub fn find_key(query: &str) -> Option<&'static KeyDef> {
    if let Ok(slot) = query.parse::<u8>() {
        if let Some(k) = KEY_LAYOUT.iter().find(|k| k.slot == slot) {
            return Some(k);
        }
    }
    let q = query.trim().to_ascii_lowercase();
    KEY_LAYOUT.iter().find(|k| {
        let n = k.name.to_ascii_lowercase();
        n == q
            || n.split_whitespace().next() == Some(q.as_str())
            || match q.as_str() {
                "backspace" | "bs" => k.slot == 92,
                "delete" | "del" => k.slot == 106,
                "spacebar" | "space" | "spc" => k.slot == 83,
                "grave" | "tilde" | "`" => k.slot == 16,
                "backslash" | "\x5c" => k.slot == 60,
                "quote" | "'" => k.slot == 59,
                "lshift" | "l-shift" => k.slot == 64,
                "rshift" | "r-shift" => k.slot == 75,
                "lctrl" | "l-ctrl" => k.slot == 80,
                "rctrl" | "r-ctrl" => k.slot == 87,
                "lwin" | "l-win" | "super" => k.slot == 81,
                "lalt" | "l-alt" => k.slot == 82,
                "ralt" | "r-alt" => k.slot == 84,
                "up" => k.slot == 90,
                "down" => k.slot == 89,
                "left" => k.slot == 88,
                "right" => k.slot == 91,
                _ => false,
            }
    })
}

pub fn hid_name(hid: u8) -> String {
    if hid == 0 {
        return "Откл.".into();
    }
    if let Some(k) = KEY_LAYOUT.iter().find(|k| k.hid == hid) {
        return k.name.into();
    }
    if let Some((name, _)) = EXTENDED_PALETTE.iter().find(|(_, h)| *h == hid) {
        return (*name).into();
    }
    match hid {
        231 => "R-Win".into(),
        _ => format!("HID({hid})"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyAction {
    pub page_type: u8,
    pub p1: u8,
    pub p2: u8,
    pub p3: u8,
}

impl KeyAction {
    pub fn from_bytes(b: [u8; 4]) -> Self {
        Self { page_type: b[0], p1: b[1], p2: b[2], p3: b[3] }
    }

    pub fn to_bytes(self) -> [u8; 4] {
        [self.page_type, self.p1, self.p2, self.p3]
    }

    pub fn keyboard(hid: u8) -> Self {
        Self { page_type: 2, p1: 0, p2: hid, p3: 0 }
    }

    pub fn consumer(usage: u16) -> Self {
        Self {
            page_type: 3,
            p1: (usage & 0xFF) as u8,
            p2: (usage >> 8) as u8,
            p3: 0,
        }
    }

    pub fn describe(&self) -> String {
        if self.page_type >= 128 {
            let fn1 = ((self.page_type & 0x7F) as u16) << 8 | self.p1 as u16;
            let _fn2 = (self.p2 as u16) << 8 | self.p3 as u16;
            return format!("FnV2({fn1:#06x})");
        }
        if let Some(sp) = SPECIAL_PALETTE.iter().find(|s| s.action == *self) {
            return sp.label.into();
        }
        match self.page_type {
            0 => "По умолч.".into(),
            1 => format!("Мышь({}, {})", self.p1, self.p2),
            2 => hid_name(self.p2),
            3 => format!("Медиа(0x{:04X})", u16::from_le_bytes([self.p1, self.p2])),
            6 => format!("Макрос #{}", self.p1 + 1),
            8 => format!("DKS #{}", self.p1 + 1),
            9 => format!("MT({}/{})", hid_name(self.p1), hid_name(self.p2)),
            10 => format!("TGL({})", hid_name(self.p1)),
            11 => format!("SOCD({}/{})", hid_name(self.p2), hid_name(self.p3)),
            12 => format!("RS({}/{})", hid_name(self.p2), hid_name(self.p3)),
            13 => {
                let v = ((self.p1 as u32) << 16) | ((self.p2 as u32) << 8) | self.p3 as u32;
                format!("Func({v})")
            }
            14 => format!("END({}, {})", self.p1, self.p2),
            15 => format!("MPT({}, {}, {})", self.p1, self.p2, self.p3),
            x => format!("Raw({x},{},{},{})", self.p1, self.p2, self.p3),
        }
    }
}

