//! Speaker setup records and sprite origins from `0x13E78`.

/// Base used by the original setup leaf when computing sprite IDs.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum SpriteOrigin {
    Absolute,
    Protagonist,
    Companion,
}

impl SpriteOrigin {
    pub(crate) fn resolve(self, offset: i32, protagonist: i32, companion: i32) -> i32 {
        offset
            + match self {
                Self::Absolute => 0,
                Self::Protagonist => protagonist,
                Self::Companion => companion,
            }
    }
}

/// Sprite set and line count from the `0x13E78` leaves. Absolute, protagonist,
/// and companion IDs remain explicit because several office scenes swap roles.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ItemSetup {
    pub(crate) id: u32,
    pub(crate) lines: usize,
    pub(crate) npc_idle_a: i32,
    pub(crate) npc_idle_b: i32,
    pub(crate) npc_talk_a: i32,
    pub(crate) npc_talk_b: i32,
    pub(crate) npc_listen_a: i32,
    pub(crate) npc_listen_b: i32,
    pub(crate) npc_color: u8,
    pub(crate) player_color: u8,
    pub(crate) player_origin: SpriteOrigin,
    pub(crate) npc_origin: SpriteOrigin,
    pub(crate) actor_override: Option<(SpriteOrigin, i32)>,
    pub(crate) keep_walker: bool,
    /// Original player head offsets, resolved against `player_origin`.
    pub(crate) player_talk_offset: i32,
    pub(crate) player_listen_offset: i32,
}

const CASH: (i32, i32, i32, i32, i32, i32, u8) = (0x57, 0, 0x58, 0, 0x57, 0, 0xD7);
// 0x14859..0x148F7: shared leaf for scenes 7/8, count = 4 + (id != 7).
const WARDEN: (i32, i32, i32, i32, i32, i32, u8) = (0x55, 0, 0x58, 0x57, 0x58, 0x56, 0xD7);
const HELPER: (i32, i32, i32, i32, i32, i32, u8) = (0x49, 0, 0x4C, 0, 0x49, 0, 0xD7);
const SHOP: (i32, i32, i32, i32, i32, i32, u8) = (0x59, 0, 0x53, 0x54, 0x59, 0, 0xD7);
// 0x148F8..0x14994: rental clerk, count = 4 + (id != 0x0D).
const RENTAL: (i32, i32, i32, i32, i32, i32, u8) = (0x54, 0, 0x56, 0x52, 0x54, 0, 0xB7);
// 0x14995..0x14A1F: Sabrina's entrance greeting and call to the show.
const SABRINA: (i32, i32, i32, i32, i32, i32, u8) = (0x52, 0x54, 0x54, 0x53, 0x52, 0x54, 0xD7);
// 0x14A20 / 0x14AA4: room-9 dialogues use player heads +8/+1.
const GERDA: (i32, i32, i32, i32, i32, i32, u8) = (0x54, 0x56, 0x55, 0x56, 0x54, 0x56, 0xD0);
const VIKTOR: (i32, i32, i32, i32, i32, i32, u8) = (0x58, 0, 0x59, 0x5A, 0x58, 0, 0xD0);
// 0x14B31: Alfred at the rear of the circus.
const ALFRED: (i32, i32, i32, i32, i32, i32, u8) = (0x58, 0, 0x5A, 0x5B, 0x58, 0, 0xD0);
// 0x15627 / 0x156D8: Gerda's two kitchen positions.
const GERDA_KITCHEN: (i32, i32, i32, i32, i32, i32, u8) =
    (0x51, 0x58, 0x52, 0x58, 0x51, 0x58, 0xD0);
const GERDA_STOVE: (i32, i32, i32, i32, i32, i32, u8) = (0x59, 0x5B, 0x5A, 0x5B, 0x59, 0x5B, 0xD0);
// 0x152A5: office speaker. 0x155A1 selects the other office speaker.
const OFFICE_SPEAKER: (i32, i32, i32, i32, i32, i32, u8) =
    (0x54, 0x55, 0x53, 0x55, 0x54, 0x55, 0xEF);
const OFFICE_SECOND_SPEAKER: (i32, i32, i32, i32, i32, i32, u8) =
    (0x58, 0x59, 0x57, 0x59, 0x58, 0x59, 0xD0);
// 0x14D7B / 0x159E5, 0x157AC, and 0x1582D..0x159E4: room 21.
const SITTING_VISITOR: (i32, i32, i32, i32, i32, i32, u8) = (0x5A, 0, 0x59, 0x5B, 0x58, 0x5B, 0xD0);
const SERGE_SITTING: (i32, i32, i32, i32, i32, i32, u8) = (0x65, 0x50, 0x51, 0x65, 0x65, 0, 0xD0);
const SABRINA_SITTING: (i32, i32, i32, i32, i32, i32, u8) = (0x57, 0x56, 0x55, 0x57, 0x57, 0, 0xD0);
// 0x160F6: Bluff's idle and listening poses intentionally differ.
const BLUFF: (i32, i32, i32, i32, i32, i32, u8) = (0x58, 0, 0x5B, 0x59, 0x5A, 0, 0xD0);
// 0x14BE3: Alfred in the fore-tent.
const ALFRED_FORETENT: (i32, i32, i32, i32, i32, i32, u8) = (0x54, 0, 0x55, 0x57, 0x54, 0, 0xEF);
// 0x14234 / 0x15CDF: Serge's ordinary bedroom position.
const SERGE_BEDROOM: (i32, i32, i32, i32, i32, i32, u8) = (0x55, 0, 0x54, 0x5C, 0x55, 0, 0xD0);
// 0x15D6B, 0x15E02, and 0x15E9F / 0x15F36: room-23 speakers.
const BEDROOM_VISITOR: (i32, i32, i32, i32, i32, i32, u8) = (0x54, 0, 0x55, 0, 0x54, 0, 0xD0);
const SABRINA_DRESSING: (i32, i32, i32, i32, i32, i32, u8) = (0x5D, 0, 0x5C, 0x60, 0x5B, 0, 0xD0);
const SABRINA_BEDROOM: (i32, i32, i32, i32, i32, i32, u8) =
    (0x5A, 0x61, 0x59, 0x61, 0x5A, 0x61, 0xD0);
const SERGE_RING: (i32, i32, i32, i32, i32, i32, u8) = (0x59, 0, 0x5B, 0x5A, 0x59, 0, 0xD0);

macro_rules! item {
    ($id:expr, $lines:expr, $set:expr, $abs:expr, $talk:expr, $listen:expr) => {
        ItemSetup {
            player_talk_offset: $talk,
            player_listen_offset: $listen,
            ..item!($id, $lines, $set, $abs)
        }
    };
    ($id:expr, $lines:expr, $set:expr, $abs:expr) => {
        ItemSetup {
            id: $id,
            lines: $lines,
            npc_idle_a: $set.0,
            npc_idle_b: $set.1,
            npc_talk_a: $set.2,
            npc_talk_b: $set.3,
            npc_listen_a: $set.4,
            npc_listen_b: $set.5,
            npc_color: $set.6,
            player_color: 0xA7,
            player_origin: if $abs {
                SpriteOrigin::Absolute
            } else {
                SpriteOrigin::Protagonist
            },
            npc_origin: SpriteOrigin::Absolute,
            actor_override: None,
            keep_walker: false,
            player_talk_offset: 9,
            player_listen_offset: 2,
        }
    };
}

/// The setup leaves: `0x14709` for 0/1,
/// `0x14782` for the ca items, `0x14553` for the gr items.
pub(crate) const ITEM_SETUPS: &[ItemSetup] = &[
    item!(0x00, 12, CASH, true),
    item!(0x01, 13, CASH, true),
    item!(0x02, 3, CASH, false),
    item!(0x03, 6, CASH, false),
    item!(0x04, 10, CASH, false),
    item!(0x05, 3, CASH, false),
    item!(0x06, 5, CASH, false),
    item!(0x8F, 5, CASH, false),
    item!(0x07, 4, WARDEN, false),
    item!(0x08, 5, WARDEN, false),
    item!(0x09, 3, SHOP, false),
    item!(0x0A, 4, SHOP, false),
    item!(0x0B, 4, SHOP, false),
    item!(0x0C, 5, SHOP, false),
    item!(0x0D, 4, RENTAL, false),
    item!(0x0E, 5, RENTAL, false),
    item!(0x0F, 7, SABRINA, false),
    item!(0x10, 4, SABRINA, false),
    item!(0x15, 3, ALFRED_FORETENT, false),
    item!(0x16, 9, ALFRED_FORETENT, false),
    item!(0x17, 2, (0, 0, 0, 0, 0, 0, 0xEF), false),
    item!(0x18, 3, (0x57, 0, 0x54, 0x58, 0x57, 0, 0xD0), false),
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0)),
        ..item!(0x19, 4, SERGE_RING, true, 0, 0)
    },
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0)),
        ..item!(0x1A, 3, (0x65, 0, 0x66, 0x68, 0x65, 0, 0xD0), true, 0, 0)
    },
    item!(
        0x1B,
        5,
        (0x67, 0x68, 0x66, 0x68, 0x67, 0x68, 0xD0),
        false,
        10,
        3
    ),
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0)),
        ..item!(0x1C, 4, SERGE_RING, true, 0, 0)
    },
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0)),
        player_color: 0,
        ..item!(0x1D, 3, (0x57, 0, 0x55, 0x58, 0x57, 0, 0xD0), true, 0, 0)
    },
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0)),
        ..item!(0x1E, 4, SERGE_RING, true, 0, 0)
    },
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0)),
        ..item!(0x1F, 4, SERGE_RING, true, 0, 0)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x11, 14, GERDA, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x12, 17, VIKTOR, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x13, 7, ALFRED, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x14, 16, ALFRED, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x20, 9, OFFICE_SPEAKER, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x31, 2, OFFICE_SPEAKER, false)
    },
    ItemSetup {
        player_origin: SpriteOrigin::Companion,
        player_talk_offset: 8,
        player_listen_offset: 1,
        actor_override: Some((SpriteOrigin::Companion, 1)),
        keep_walker: true,
        ..item!(0x32, 5, OFFICE_SPEAKER, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x33, 7, OFFICE_SPEAKER, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x34, 40, OFFICE_SPEAKER, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        npc_origin: SpriteOrigin::Companion,
        ..item!(0x35, 5, (2, 0, 9, 0, 2, 0, 0xE0), false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x36, 13, OFFICE_SECOND_SPEAKER, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        npc_origin: SpriteOrigin::Companion,
        ..item!(0x37, 5, (2, 0, 9, 0, 2, 0, 0xE0), false)
    },
    item!(0x38, 1, GERDA_KITCHEN, false),
    item!(0x39, 6, GERDA_KITCHEN, false),
    item!(0x3A, 12, GERDA_KITCHEN, false),
    item!(0x3B, 11, GERDA_STOVE, false),
    item!(0x3C, 8, GERDA_STOVE, false),
    item!(0x3D, 14, GERDA_STOVE, false),
    item!(0x3E, 8, GERDA_KITCHEN, false),
    item!(0x23, 9, SITTING_VISITOR, false, 8, 1),
    item!(0x25, 6, SITTING_VISITOR, false, 8, 1),
    item!(0x29, 33, (0x51, 0, 0x52, 0x53, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x2A, 3, (0x51, 0, 0x52, 0x53, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x1BC, 6, (0x51, 0, 0x52, 0x53, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x2B, 4, (0x54, 0, 0x57, 0x55, 0x54, 0, 0xD0), false),
    item!(0x2D, 4, (0x52, 0, 0x53, 0x55, 0x52, 0, 0xD0), false, 8, 1),
    item!(0x2E, 6, (0x52, 0, 0x51, 0, 0x52, 0, 0xD0), false),
    item!(0x14D, 9, (0x52, 0, 0x51, 0, 0x52, 0, 0xD0), false),
    item!(0x2F, 5, (0x53, 0, 0x55, 0x57, 0x53, 0, 0xD0), false, 8, 1),
    item!(0x30, 9, (0x5B, 0, 0x5C, 0x5E, 0x5B, 0, 0xD0), false),
    item!(0x3F, 6, SERGE_SITTING, false, 8, 1),
    item!(0x40, 6, SABRINA_SITTING, false, 8, 1),
    item!(0x41, 7, SERGE_SITTING, false, 8, 1),
    item!(0x42, 4, SABRINA_SITTING, false, 8, 1),
    item!(0x43, 4, SABRINA_SITTING, false, 8, 1),
    item!(0x44, 5, SERGE_SITTING, false, 8, 1),
    item!(0x45, 3, SABRINA_SITTING, false, 8, 1),
    item!(0x46, 5, SERGE_SITTING, false, 8, 1),
    item!(0x47, 8, SABRINA_SITTING, false),
    item!(0x48, 5, SERGE_BEDROOM, false),
    item!(
        0x49,
        24,
        (0x64, 0x61, 0x64, 0x60, 0x64, 0x61, 0xD0),
        false,
        8,
        1
    ),
    item!(0x4A, 8, SITTING_VISITOR, false, 8, 1),
    item!(0x4B, 8, SERGE_BEDROOM, false),
    item!(0x4C, 17, SERGE_BEDROOM, false),
    item!(0x4D, 6, SERGE_BEDROOM, false),
    item!(0x4E, 19, (0x57, 0, 0x58, 0x5B, 0x57, 0, 0xD0), false, 10, 3),
    item!(0x4F, 7, (0x56, 0, 0x56, 0, 0x56, 0, 0xD0), false),
    item!(0x50, 34, SERGE_BEDROOM, false),
    item!(0x51, 6, BEDROOM_VISITOR, false),
    item!(0x52, 3, SABRINA_DRESSING, false),
    item!(0x53, 13, SABRINA_BEDROOM, true, 0x66, 0x65),
    item!(0x54, 10, SABRINA_BEDROOM, false),
    item!(
        0x57,
        8,
        (0x5B, 0, 0x5C, 0x5E, 0x5A, 0x5E, 0xD0),
        false,
        8,
        1
    ),
    item!(0xDE, 6, BEDROOM_VISITOR, false),
    item!(0x58, 6, BLUFF, false, 8, 1),
    item!(0x59, 19, BLUFF, false, 8, 1),
    item!(0x5A, 6, BLUFF, false, 8, 1),
    item!(0x5B, 8, BLUFF, false, 8, 1),
    item!(0x5C, 14, BLUFF, false, 8, 1),
    item!(0x5D, 11, (0, 0, 0, 0, 0, 0, 0xD0), false, 8, 1),
    item!(
        0x5E,
        8,
        (0x5A, 0x56, 0x58, 0x5A, 0x5A, 0x56, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x5F,
        4,
        (0x5A, 0x56, 0x58, 0x5A, 0x5A, 0x56, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x60,
        3,
        (0x5A, 0x56, 0x57, 0x5A, 0x5A, 0x56, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x62,
        13,
        (0x5D, 0x64, 0x5C, 0x64, 0x5D, 0x64, 0xD0),
        false,
        7,
        0
    ),
    item!(
        0x63,
        9,
        (0x5D, 0x64, 0x5C, 0x64, 0x5D, 0x64, 0xD0),
        false,
        7,
        0
    ),
    item!(0x65, 6, (0, 0, 0, 0, 0, 0, 0xD0), false, 7, 0),
    item!(0x66, 3, (0, 0, 0, 0, 0, 0, 0xD0), false),
    item!(0x67, 9, (0x5C, 0, 0x5D, 0x5F, 0x5E, 0, 0xD0), false, 10, 3),
    item!(0x68, 11, (0x55, 0, 0x54, 0x56, 0x55, 0, 0xD0), false),
    item!(0x69, 34, (0x5A, 0, 0x5B, 0x5C, 0x5A, 0, 0xD0), false),
    item!(0xEA, 27, (0x5A, 0, 0x5B, 0x5C, 0x5A, 0, 0xD0), false),
    item!(0x6A, 6, (0x55, 0, 0x54, 0x56, 0x55, 0, 0xD0), false),
    item!(0x6B, 8, (0x55, 0, 0x54, 0x56, 0x55, 0, 0xD0), false),
    item!(0x6C, 11, (0x55, 0, 0x54, 0x56, 0x55, 0, 0xD0), false),
    item!(0x6D, 10, (0x51, 0, 0x55, 0x52, 0x51, 0, 0xD0), false),
    item!(
        0x72,
        15,
        (0x50, 0x53, 0x51, 0x53, 0x50, 0x53, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x73,
        14,
        (0x50, 0x53, 0x51, 0x53, 0x50, 0x53, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x74,
        1,
        (0x50, 0x53, 0x51, 0x53, 0x50, 0x53, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x75,
        15,
        (0x50, 0x53, 0x51, 0x53, 0x50, 0x53, 0xD0),
        false,
        8,
        1
    ),
    item!(0x76, 7, (0x50, 0, 0x51, 0x53, 0x50, 0, 0xD0), false, 8, 1),
    item!(0x77, 2, (0x50, 0, 0x51, 0x53, 0x50, 0, 0xD0), false, 8, 1),
    item!(0x78, 8, (0x50, 0, 0x51, 0x53, 0x50, 0, 0xD0), false, 8, 1),
    item!(0x79, 2, (0x50, 0, 0x51, 0x53, 0x50, 0, 0xD0), false, 8, 1),
    item!(0x7A, 27, (0x52, 0, 0x53, 0x54, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x7B, 4, (0x52, 0, 0x53, 0x54, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x7C, 4, (0x52, 0, 0x53, 0x54, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x7D, 11, (0x52, 0, 0x53, 0x54, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x7E, 7, (0x52, 0, 0x53, 0x54, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x7F, 9, (0x52, 0, 0x53, 0x54, 0x51, 0, 0xD0), false, 8, 1),
    item!(0x80, 15, (0, 0, 0, 0, 0, 0, 0xD0), false),
    item!(0x81, 4, (0, 0, 0, 0, 0, 0, 0xD0), false),
    item!(0x82, 4, (0, 0, 0, 0, 0, 0, 0xD0), false),
    item!(0x83, 8, (0, 0, 0, 0, 0, 0, 0xD0), false, 7, 0),
    item!(0x84, 11, (0x51, 0, 0x52, 0, 0x53, 0, 0xD0), false),
    item!(0x85, 9, (0x59, 0, 0x58, 0, 0x59, 0, 0xD0), false, 8, 1),
    item!(
        0x86,
        9,
        (0x54, 0x56, 0x53, 0x56, 0x54, 0x56, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x88,
        7,
        (0x54, 0x56, 0x53, 0x56, 0x54, 0x56, 0xD0),
        false,
        8,
        1
    ),
    item!(0x6E, 6, (0x51, 0, 0x55, 0x52, 0x51, 0, 0xD0), false),
    item!(0x6F, 6, (0x51, 0, 0x55, 0x52, 0x51, 0, 0xD0), false),
    item!(0x70, 27, (0x51, 0, 0x55, 0x52, 0x51, 0, 0xD0), false),
    item!(
        0x71,
        16,
        (0x68, 0x6A, 0x69, 0x6A, 0x68, 0x6A, 0xD0),
        false,
        8,
        1
    ),
    item!(
        0x8D,
        19,
        (0x5A, 0x56, 0x58, 0x5A, 0x5A, 0x56, 0xD0),
        false,
        8,
        1
    ),
    ItemSetup {
        player_talk_offset: 0x20,
        ..item!(0x8E, 6, (0, 0, 0, 0, 0, 0, 0xD0), false)
    },
    item!(0x89, 6, (0, 0, 0, 0, 0, 0, 0xD0), false, 8, 1),
    item!(0x92, 5, HELPER, false),
    item!(0x93, 11, HELPER, false),
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0x5A)),
        keep_walker: true,
        ..item!(0x94, 22, HELPER, true, 0x5B, 0x5A)
    },
    ItemSetup {
        actor_override: Some((SpriteOrigin::Absolute, 0x5A)),
        keep_walker: true,
        ..item!(0x95, 20, HELPER, true, 0x5B, 0x5A)
    },
    item!(0x96, 3, HELPER, false),
    item!(0x99, 4, HELPER, false),
    item!(0x9A, 5, HELPER, false),
    item!(0x9D, 9, HELPER, false),
    item!(0xA1, 7, HELPER, false), // 0x145D2; table 0x13D48[15] -> 0x14BB5
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x22B, 12, OFFICE_SPEAKER, false)
    },
    ItemSetup {
        player_talk_offset: 8,
        player_listen_offset: 1,
        ..item!(0x22C, 7, OFFICE_SPEAKER, false)
    },
    ItemSetup {
        player_origin: SpriteOrigin::Companion,
        player_talk_offset: 8,
        player_listen_offset: 1,
        npc_origin: SpriteOrigin::Protagonist,
        actor_override: Some((SpriteOrigin::Companion, 1)),
        ..item!(0x22D, 12, (1, 0, 8, 0, 1, 0, 0xEF), false)
    },
];
