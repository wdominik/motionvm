//! Songs and samples: routines of segments `00B2h` and `085Dh`.
//!
//! The sound driver is not part of the program's image. Where one is
//! loaded, the program reaches it through a row of slots in segment
//! `1188h`, which the image holds as jumps to a routine that returns
//! zero: the music driver's from `0305h` on, the digital one's from
//! `0431h` on, and those of a driver of notes by number. The words the
//! routines here go by are set while the program starts: `[009Eh]` once
//! the driver's music is set up (`0x0D69`), `[00A2h]` and `[00A4h]`
//! together once its digital sound is (`0x0DFD`, `0x0E03`).

use super::{Engine, helpers, paths};
use crate::titles::parsec1993::Far;

/// `DS:009Eh`: zero where the program runs without music.
const MUSIC: u16 = 0x9E;
/// `DS:00A0h`: nonzero with the driver of notes by number.
const NOTES: u16 = 0xA0;
/// `DS:00A2h` and `DS:00A4h`: each nonzero with digital sound.
const DIGITAL: u16 = 0xA2;
const BANKS: u16 = 0xA4;
/// `DS:00A6h`: zero while sound is switched off.
const SOUND: u16 = 0xA6;
/// `DS:00A8h`: the count the last song was started with.
const COUNT: u16 = 0xA8;
/// `DS:00AAh`: the far pointer to that song where the count was `FFFFh`,
/// else null.
const LASTING: u16 = 0xAA;
/// `DS:02AAh`: the three bytes `PLX` (`0x1286`).
const MARK: u16 = 0x2AA;
/// `DS:2F48h`: the far pointer to the archive of songs, null until
/// [`setup`] has opened it.
const ARCHIVE: u16 = 0x2F48;
/// `DS:1329h`: the archive's name.
const ARCHIVE_NAME: u16 = 0x1329;

/// `00B2h:071Fh(song, count)` (`0x123F`–`0x134C`): starts a song.
///
/// Nothing happens without music or for a null song (`0x1247`–`0x1259`).
/// The count and, for a count of `FFFFh`, the song are noted, and that is
/// all while sound is off (`0x125C`–`0x1280`). A song that begins with
/// `PLX` goes to the driver as it is, behind two null pointers for
/// `1188h:0445h` with digital sound (`0x129C`–`0x12B9`). Any other holds
/// nine double words from `+10h` on that count from its start; they are
/// turned into far pointers once, and the double word at `+34h`, zero
/// until then, becomes `FFFFh:FFFFh` to say so (`0x12C8`–`0x12F6`). Its
/// `+14h` and `+38h` go to `1188h:0445h` where `[00A4h]` is set, two null
/// pointers where only `[00A2h]` is (`0x12FC`–`0x1328`), and the driver
/// gets the far pointer at its `+10h` (`0x1330`–`0x133B`). The count
/// follows in either case (`0x1343`).
pub(crate) fn start(api: &mut dyn Engine, song: Far, count: u16) {
    if api.word(MUSIC) == 0 || song == Far::NULL {
        return;
    }
    api.set_word(COUNT, count);
    let lasting = if count == 0xFFFF { song } else { Far::NULL };
    api.set_word(LASTING + 2, lasting.seg);
    api.set_word(LASTING, lasting.off);
    if api.word(SOUND) == 0 {
        return;
    }
    let mark = api.ds(MARK);
    let data = if helpers::common(api, song, mark, 3) == 3 {
        if api.word(DIGITAL) != 0 {
            api.sound_bank(Far::NULL, Far::NULL); // 0x12AB
        }
        song
    } else {
        if api.far_word(song.at(0x34)) | api.far_word(song.at(0x36)) == 0 {
            paths::relocate(api, song, song.at(0x10), 9); // 0x12E5
            api.set_far_word(song.at(0x36), 0xFFFF);
            api.set_far_word(song.at(0x34), 0xFFFF);
        }
        if api.word(BANKS) != 0 {
            api.sound_bank(song.at(0x14), song.at(0x38)); // 0x1328
        } else if api.word(DIGITAL) != 0 {
            api.sound_bank(Far::NULL, Far::NULL);
        }
        Far {
            off: api.far_word(song.at(0x10)),
            seg: api.far_word(song.at(0x12)),
        }
    };
    api.sound_song(data); // 0x133B
    api.sound_count(count); // 0x1344
}

/// `085Dh:0028h(index)` (`0x85F8`–`0x8631`): the far pointer to song
/// `index` of the archive, brought into a block of its own, or null
/// without music. The archive is opened at the first call that finds its
/// pointer null (`0x8602`–`0x860C`).
pub(crate) fn lookup(api: &mut dyn Engine, index: u16) -> Far {
    if api.word(MUSIC) == 0 {
        return Far::NULL;
    }
    if api.word(ARCHIVE) | api.word(ARCHIVE + 2) == 0 {
        setup(api); // 0x860C
    }
    let archive = Far {
        off: api.word(ARCHIVE),
        seg: api.word(ARCHIVE + 2),
    };
    api.archive_entry(archive, index, Far::NULL, 0, 0) // 0x8622
}

/// `085Dh:0009h()` (`0x85D9`–`0x85F7`): opens the archive of songs, with
/// music only.
pub(crate) fn setup(api: &mut dyn Engine) {
    if api.word(MUSIC) == 0 {
        return;
    }
    let name = api.ds(ARCHIVE_NAME);
    let archive = api.archive_open(name, Far::NULL); // 0x85E8
    api.set_word(ARCHIVE + 2, archive.seg);
    api.set_word(ARCHIVE, archive.off);
}

/// `00B2h:082Dh(ms)` (`0x134D`–`0x139D`) as far as its wait: fades the
/// song out, where there is music and sound is on. A negative length is
/// the fade's negated, and the routine waits until the song is silent
/// (`0x136E`–`0x1389`): `true`, and [`fades`] and [`faded`] are the rest.
/// Else the lasting song is forgotten, whatever sounds (`0x1390`).
pub(crate) fn fade(api: &mut dyn Engine, ms: u16) -> bool {
    if api.word(SOUND) != 0 && api.word(MUSIC) != 0 {
        if ms.cast_signed() < 0 {
            api.sound_fade(ms.wrapping_neg()); // 0x1373
            return true;
        }
        api.sound_fade(ms); // 0x1366
    }
    forget(api);
    false
}

/// The wait of [`fade`] (`0x1379`–`0x1389`): whether a song still plays
/// at a level above zero, signed. The level is asked for only while one
/// plays.
pub(crate) fn fades(api: &mut dyn Engine) -> bool {
    api.sound_pass() != 0 && api.sound_level().cast_signed() > 0
}

/// What follows the wait of [`fade`] (`0x138D`–`0x139B`).
pub(crate) fn faded(api: &mut dyn Engine) {
    stop(api);
    forget(api);
}

/// `00B2h:087Eh()` (`0x139E`–`0x13BF`): stops the song and has the digital
/// driver let go of its voices, whatever the words say.
pub(crate) fn stop(api: &mut dyn Engine) {
    api.sound_halt(); // 0x139E
    api.sound_bank(Far::NULL, Far::NULL); // 0x13AB
    forget(api);
}

/// `0x1390`–`0x139B` and `0x13B3`–`0x13BE`: no song lasts.
fn forget(api: &mut dyn Engine) {
    api.set_word(LASTING + 2, 0);
    api.set_word(LASTING, 0);
}

/// `00B2h:08A0h(sample, id, repeats)` (`0x13C0`–`0x1402`): plays a sample
/// where there is digital sound and one is given; else, with the driver
/// of notes, the note `id`, where it is not zero. Nothing while sound is
/// off.
pub(crate) fn effect(api: &mut dyn Engine, sample: Far, id: u16, repeats: u16) {
    if api.word(SOUND) == 0 {
        return;
    }
    if api.word(DIGITAL) != 0 && sample != Far::NULL {
        api.sound_effect(sample, repeats); // 0x13E5
    } else if api.word(NOTES) != 0 && id != 0 {
        api.sound_note(id); // 0x13FB
    }
}

/// `00B2h:08E3h()` (`0x1403`–`0x1427`): stops the samples, or the driver
/// of notes where there is no digital sound. Nothing while sound is off.
/// The digital driver is handed 1, which has it wait for its interrupt.
pub(crate) fn effects_stop(api: &mut dyn Engine) {
    if api.word(SOUND) == 0 {
        return;
    }
    if api.word(DIGITAL) != 0 {
        api.sound_effects_halt(1); // 0x1413
    } else if api.word(NOTES) != 0 {
        api.sound_notes_halt(); // 0x1422
    }
}
