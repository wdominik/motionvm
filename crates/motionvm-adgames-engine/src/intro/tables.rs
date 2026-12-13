//! Intro credits and kidnapping dialogue from the `0x3C528` case table.

/// Kidnapping dialogue, cases 29..=42: (speaker color, voc, spoken-line VA,
/// debug-line VA shown instead when `[0x68EDF] == 1`; zero = none).
pub(super) struct Dialogue {
    pub(super) color: u8,
    pub(super) voc: &'static str,
    pub(super) text_va: u32,
    pub(super) debug_text_va: u32,
}

pub(super) const DIALOGUE: [Dialogue; 14] = [
    // case 29
    Dialogue {
        color: 0xA7,
        voc: "frtt_1.voc",
        text_va: 0xA2E70,
        debug_text_va: 0xA2E18,
    },
    // case 30
    Dialogue {
        color: 0xD7,
        voc: "satt2.voc",
        text_va: 0xA2F14,
        debug_text_va: 0xA2EB4,
    },
    // case 31
    Dialogue {
        color: 0xD7,
        voc: "jett_3.voc",
        text_va: 0xA2FC4,
        debug_text_va: 0xA2F60,
    },
    // case 32
    Dialogue {
        color: 0xD7,
        voc: "satt4.voc",
        text_va: 0xA305C,
        debug_text_va: 0xA3004,
    },
    // case 33
    Dialogue {
        color: 0xA7,
        voc: "frtt5.voc",
        text_va: 0xA30C8,
        debug_text_va: 0xA3070,
    },
    // case 34
    Dialogue {
        color: 0xD7,
        voc: "satt_6.voc",
        text_va: 0xA3170,
        debug_text_va: 0xA3110,
    },
    // case 35
    Dialogue {
        color: 0xD7,
        voc: "jett_7.voc",
        text_va: 0xA3218,
        debug_text_va: 0xA31B4,
    },
    // case 36
    Dialogue {
        color: 0xD7,
        voc: "satt8.voc",
        text_va: 0xA3298,
        debug_text_va: 0xA3258,
    },
    // case 37
    Dialogue {
        color: 0xA7,
        voc: "frtt9.voc",
        text_va: 0xA3340,
        debug_text_va: 0xA32E8,
    },
    // case 38
    Dialogue {
        color: 0xD7,
        voc: "satt10.voc",
        text_va: 0xA33D8,
        debug_text_va: 0xA338C,
    },
    // case 39 (no debug variant in the EXE)
    Dialogue {
        color: 0xA7,
        voc: "jett_11.voc",
        text_va: 0xA3414,
        debug_text_va: 0,
    },
    // case 40
    Dialogue {
        color: 0xD7,
        voc: "satt_12.voc",
        text_va: 0xA3458,
        debug_text_va: 0,
    },
    // case 41
    Dialogue {
        color: 0xD7,
        voc: "frtt_13.voc",
        text_va: 0xA34BC,
        debug_text_va: 0,
    },
    // case 42
    Dialogue {
        color: 0xD7,
        voc: "satt_14.voc",
        text_va: 0xA351C,
        debug_text_va: 0,
    },
];

/// Credits cases 47..=54: (voc, color, credits index).
pub(super) const CREDIT_CASES: [(&str, u8, usize); 8] = [
    ("DRMUD.VOC", 0xE0, 0),
    ("FFFT2.VOC", 0xD7, 1),
    ("PUI.VOC", 0xD2, 2),
    ("APPLAUS.VOC", 0xD7, 3),
    ("KASSE.VOC", 0xE0, 4),
    ("BOIN17A.VOC", 0xE0, 5),
    ("FXFEDER.VOC", 0xE0, 6),
    ("BOINGZ3.VOC", 0xC2, 7),
];
