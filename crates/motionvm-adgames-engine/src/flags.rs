//! Shared indices into the original saved byte block at `D[68ED0]`.
//!
//! Each role is read from the handlers that test and write the byte. The
//! shipping `CRAZY.EXE` SHA-256 is
//! `9341f4748ed467a95500ffb95f5beea1d6890fd11699e72d97a75e0c6b66b31d`.
//! These are offsets, not normalized booleans: callers retain byte comparisons,
//! wrapping writes, and explicit little-endian DWORD slices. Room-only indices
//! stay in their room modules. Statement/suspect bytes also feed board tables.

/// The block's size, from `D[68ED0]` to `D[69288]`.
pub(crate) const LEN: usize = 0x3B8;

/// The dword at offset `at`, as the program reads it. Every caller names an
/// offset of the block; one whose dword would run past the end reads zero.
pub(crate) fn dword(flags: &[u8; LEN], at: usize) -> u32 {
    flags
        .get(at..)
        .and_then(<[u8]>::first_chunk)
        .map_or(0, |bytes| u32::from_le_bytes(*bytes))
}

/// The dword at offset `at`, read signed, as the program's signed tests do.
pub(crate) fn signed(flags: &[u8; LEN], at: usize) -> i32 {
    crate::num::signed_dword(dword(flags, at))
}

/// Stores `value` as the dword at offset `at`; past the end of the block
/// nothing is written.
pub(crate) fn set_dword(flags: &mut [u8; LEN], at: usize, value: u32) {
    if let Some(bytes) = flags.get_mut(at..).and_then(<[u8]>::first_chunk_mut) {
        *bytes = value.to_le_bytes();
    }
}

/// `D[68ED2]`: Sound-mode DWORD low byte; the full DWORD controls music and effects (`0x1277F`).
pub(crate) const SOUND_MODE: usize = 0x2;

/// `D[68ED6]`: Speech/text-mode DWORD low byte; dialogue reads the full DWORD (`0x19C24`).
pub(crate) const SPEECH_MODE: usize = 0x6;

/// `D[68EDE]`: Text-only dialogue speed byte, decremented before the timing switch (`0x1A02E`).
pub(crate) const TEXT_SPEED: usize = 0xE;

/// `D[68EDF]`: BANANE debug byte; enables debug keys and alternate intro dialogue.
pub(crate) const DEBUG_ENABLED: usize = 0xF;

/// `D[68EE0]`: Current chapter/city, initialized to 1 by `0x189DD`.
pub(crate) const CHAPTER: usize = 0x10;

/// `D[68EE1]`: Dialogue click lock set by `0x13E78` and cleared by teardown `0x16DD0`.
pub(crate) const DIALOGUE_ACTIVE: usize = 0x11;

/// `D[68EF2]`: Count of complete PIN submissions, including a correct PIN (`0x38F38`).
pub(crate) const ATM_SUBMISSIONS: usize = 0x22;

/// `D[68EF3]`: ATM entry/response phase used by location 45 (`0x38F38`).
pub(crate) const ATM_PHASE: usize = 0x23;

/// `D[68EF5]`: Startup helper variant; dialogue dispatch selects ge/al/vl for
/// values 0/1/2 (`0x1BF0A`).
pub(crate) const HELPER_VARIANT: usize = 0x25;

/// `D[68EF6]`: Clown progression shared by ring and clown-room handlers.
pub(crate) const CLOWN_STAGE: usize = 0x26;

/// `D[68EF8]`: Chapter copied after a withdrawal request; gates later purchases and bank deposits.
pub(crate) const WITHDRAWAL_CHAPTER: usize = 0x28;

/// `D[68EF9]`: Street bank-door state, reused as the toaster-show latch in room 26.
pub(crate) const BANK_DOOR_OPEN: usize = 0x29;

/// `D[68EFC]`: Street warden scene state, also set by the rental-office departure path.
pub(crate) const WARDEN_BUSY: usize = 0x2C;

/// `D[68F00]`: Battery-bill pickup state; also gates circus entry in rooms 4 through 8.
pub(crate) const BATTERY_BILL_TAKEN: usize = 0x30;

/// `D[68F01]`: Shopkeeper progression, advanced by the shop, circus entrance, and ring.
pub(crate) const SHOPKEEPER_STAGE: usize = 0x31;

/// `D[68F07]`: Rental clerk departure state, tested by the street and rental-office handlers.
pub(crate) const RENTAL_CLERK_LEFT: usize = 0x37;

/// `D[68F0D]`: Kitchen entered state used by loc20.
pub(crate) const KITCHEN_ENTERED: usize = 0x3D;

/// `D[68F11]`: Mailbox initialization latch; room 19 and room 43 clear it on transitions.
pub(crate) const MAILBOX_INITIALIZED: usize = 0x41;

/// `D[68F17]`: Show progression shared by the office, dressing room, and kitchen.
pub(crate) const SHOW_STORY_STAGE: usize = 0x47;

/// `D[68F18]`: Manure state shared by the office and caravan-street handlers.
pub(crate) const MANURE_PLACED: usize = 0x48;

/// `D[68F1C]`: Magic conversation gate used by chapter-two puzzle and entrance branches.
pub(crate) const MAGIC_TALKED: usize = 0x4C;

/// `D[68F25]`: Shared phase for the prop-room, hypnosis, and coffin sequences.
pub(crate) const HYPNOSIS_SEQUENCE: usize = 0x55;

/// `D[68F2F]`: Kitchen sequence stage, also cleared by the corridor handler.
pub(crate) const KITCHEN_STAGE: usize = 0x5F;

/// `D[68F30]`: Companion/story progression shared by the room handlers.
pub(crate) const COMPANION_STAGE: usize = 0x60;

/// `D[68F35]`: Pig/radio quest progression shared by chapter-one room handlers.
pub(crate) const PIG_STAGE: usize = 0x65;

/// `D[68F4B]`: Machine/item exchange stage shared by the prop room and machine room.
pub(crate) const MACHINE_STAGE: usize = 0x7B;

/// `D[68F50]`: Mask/drawer progression shared by rooms 13, 16, 17, 20, and 34.
pub(crate) const MASK_STAGE: usize = 0x80;

/// `D[68F5A]`: Inventor conversation and tooth/gas progression shared by rooms 17, 32, and 38.
pub(crate) const INVENTOR_STAGE: usize = 0x8A;

/// `D[68F67]`: Pig count, advanced again by room-19 entry and the evidence board.
pub(crate) const PIG_COUNT: usize = 0x97;

/// `D[68F69]`: Ring visit/companion progression shared by the street, entrance, and ring.
pub(crate) const RING_VISIT_STAGE: usize = 0x99;

/// `D[68F6C]`: Third-show progression shared by the ring, backstage, and pendulum room.
pub(crate) const THIRD_SHOW_STAGE: usize = 0x9C;

/// `D[68F6D]`: Fourth-show progression, also tested by companion and ending paths.
pub(crate) const FOURTH_SHOW_STAGE: usize = 0x9D;

/// `D[68F6E]`: Final-chapter progression used by bank entry, street, and finale return.
pub(crate) const FINAL_CHAPTER_STAGE: usize = 0x9E;

/// `D[68F6F]`: Final progression gate; room 19 requires exactly 1, and room 33 tests it.
pub(crate) const FINAL_PROGRESS: usize = 0x9F;

/// `D[68F70]`: First-chapter story stage shared by entrance, corridor, and ring.
pub(crate) const FIRST_CHAPTER_STAGE: usize = 0xA0;

/// `D[68F71]`: Second-chapter puzzle/story stage shared by the room handlers.
pub(crate) const SECOND_CHAPTER_STAGE: usize = 0xA1;

/// `D[68F72]`: Third-chapter story stage shared by the room handlers.
pub(crate) const THIRD_CHAPTER_STAGE: usize = 0xA2;

/// `D[68F73]`: Fourth-chapter story stage shared by the room handlers.
pub(crate) const FOURTH_CHAPTER_STAGE: usize = 0xA3;

/// `D[68F74]`: Fifth-chapter story stage shared by the room handlers.
pub(crate) const FIFTH_CHAPTER_STAGE: usize = 0xA4;

/// `D[68F82]`: Live narrow-subtitle-box byte read on every new dialogue line (`0x19FD9`).
pub(crate) const NARROW_DIALOGUE: usize = 0xB2;

/// `D[68F84]`: Start of the scheduled-scene DWORD consumed by `0x170E8`.
pub(crate) const SCHEDULED_SCENE: usize = 0xB4;

/// `D[68F88]`: Boot and scheduled helpers write this room marker. No known read fully explains it.
pub(crate) const FLAG_68F88: usize = 0xB8;

/// `D[68F8C]`: Start of the saved-object DWORD restored by the modal-page path.
pub(crate) const MODAL_PAGE_SAVED_OBJECT: usize = 0xBC;

/// `D[68F94]`: Brush conversion state shared by the prop room and kitchen.
pub(crate) const BRUSH_CONVERTED: usize = 0xC4;

/// `D[68F96]`: Picture-look progression; room 18 requires exactly 2 to open the safe.
pub(crate) const PICTURE_LOOK_STAGE: usize = 0xC6;

/// `D[68F9B]`: Accepted-item latch in room 33, also used to hide Viktor in room 9.
pub(crate) const VLADIMIR_ITEM_ACCEPTED: usize = 0xCB;

/// `D[68F9C]`: Scheduled-helper cleanup request; room frames hide helper objects and clear it.
pub(crate) const HELPER_CLEANUP: usize = 0xCC;

/// `D[68F9D]`: Ordinary-board item overlay enable byte used by world composition.
pub(crate) const BOARD_ITEM_VISIBLE: usize = 0xCD;

/// `D[68F9E]`: Ordinary-board item raster position: 0 preview, 1 left, 2 right (`0x39E80`).
pub(crate) const BOARD_ITEM_POSITION: usize = 0xCE;

/// `D[68F9F]`: Requests initial suspect/statement selection on ordinary-board entry.
pub(crate) const BOARD_INITIAL_SELECTION: usize = 0xCF;

/// `D[68FA0]`: Chapter-transition mode byte; bypasses player/inventory interception.
pub(crate) const CHAPTER_TRANSITION_ACTIVE: usize = 0xD0;

/// `D[68FA1]`: Final-board mode byte; bypasses player/inventory interception.
pub(crate) const FINAL_BOARD_ACTIVE: usize = 0xD1;

/// `D[68FA2]`: Room-loader mode byte; bypasses player/inventory hits until
/// entry fade returns (`0x12055`).
pub(crate) const ROOM_ENTRY_ACTIVE: usize = 0xD2;

/// `D[68FA5]`: Final-board readiness gate shared by rooms 19 and 42.
pub(crate) const BOARD_READY: usize = 0xD5;

/// `D[68FAB]`: Final-board success gate tested by the ring finale path.
pub(crate) const FINAL_READY: usize = 0xDB;

/// `D[68FAC]`: Pig confirmation gate shared by the shop, entrance, and room 22.
pub(crate) const PIG_CONFIRMED: usize = 0xDC;

/// `D[68FAD]`: Show lock shared by the ring and backstage handlers.
pub(crate) const SHOW_LOCK: usize = 0xDD;

/// `D[69118]`: First launcher result byte, indexed by child kind at `0x1AF4C`.
pub(crate) const CHILD_RESULT_BASE: usize = 0x248;

/// `D[69119]`: Shared puzzle completion/result byte used by circus entrance and room 35.
pub(crate) const PUZZLE_RESULT: usize = 0x249;

/// `D[69120]`: External miniature puzzle completion byte tested by room 17.
pub(crate) const MINIATURE_RESULT: usize = 0x250;

/// `D[69121]`: Street statement availability; first byte of the board statement table.
pub(crate) const STREET_STATEMENT: usize = 0x251;

/// `D[69122]`: First statement granted during the hypnosis sequence in room 23.
pub(crate) const HYPNOSIS_FIRST_STATEMENT: usize = 0x252;

/// `D[69123]`: Second statement granted during the hypnosis sequence in room 23.
pub(crate) const HYPNOSIS_SECOND_STATEMENT: usize = 0x253;

/// `D[69124]`: Ring arrival statement latch, set by the room-13 arrival sequence.
pub(crate) const RING_ARRIVAL_SEEN: usize = 0x254;

/// `D[69125]`: Video-room statement availability.
pub(crate) const VIDEO_STATEMENT: usize = 0x255;

/// `D[69126]`: Rental-office greeting latch; also supplies a board statement.
pub(crate) const RENTAL_GREETED: usize = 0x256;

/// `D[69127]`: Statement latch set by the delayed player pose in room 25.
pub(crate) const PENDULUM_STATEMENT: usize = 0x257;

/// `D[69128]`: Room-29 guitar inspection latch; also supplies a board statement.
pub(crate) const GUITAR_INSPECTED: usize = 0x258;

/// `D[69129]`: Corridor photograph availability for the board statement table.
pub(crate) const CORRIDOR_PHOTOGRAPHED: usize = 0x259;

/// `D[6912A]`: Coffin-room photograph availability for the board statement table.
pub(crate) const COFFIN_PHOTOGRAPHED: usize = 0x25A;

/// `D[6912B]`: Statement availability granted by dialogue scene 2.
pub(crate) const DIALOGUE_STATEMENT: usize = 0x25B;

/// `D[6912C]`: Joined photograph availability shared by backstage and hat-room handlers.
pub(crate) const PHOTO_COMPLETE: usize = 0x25C;

/// `D[6912D]`: Street suspect availability; first byte of the board suspect table.
pub(crate) const STREET_SUSPECT: usize = 0x25D;

/// `D[6912E]`: Suspect availability granted by the hidden-object branch in room 23.
pub(crate) const HYPNOTIST_SUSPECT: usize = 0x25E;

/// `D[6912F]`: Video-room suspect availability.
pub(crate) const VIDEO_SUSPECT: usize = 0x25F;

/// `D[69130]`: Office earring pickup latch; also supplies a board suspect.
pub(crate) const OFFICE_EARRING_TAKEN: usize = 0x260;

/// `D[69131]`: Signet-ring pickup latch in room 15; also supplies a board suspect.
pub(crate) const LION_ITEM_TAKEN: usize = 0x261;

/// `D[69132]`: Castor-oil pickup latch; also supplies a board suspect.
pub(crate) const CASTOR_OIL_COLLECTED: usize = 0x262;

/// `D[69133]`: Clown suspect availability set before the chapter-three interlude.
pub(crate) const CLOWN_SUSPECT: usize = 0x263;

/// `D[69134]`: Office hair pickup latch; also supplies a board suspect.
pub(crate) const OFFICE_HAIR_TAKEN: usize = 0x264;

/// `D[69135]`: Room-33 item-inspection latch; also supplies a board suspect.
pub(crate) const VLADIMIR_ITEM_SEEN: usize = 0x265;

/// `D[69136]`: Coffin-room unlock latch; also supplies a board suspect.
pub(crate) const COFFIN_UNLOCKED: usize = 0x266;

/// `D[69137]`: First solved-suspect byte; the board indexes subsequent pairs with stride 2.
pub(crate) const FIRST_SUSPECT_SOLVED: usize = 0x267;
