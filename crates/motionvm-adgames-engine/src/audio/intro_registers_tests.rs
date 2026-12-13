//! The intro's music, write for write: the stream the FM driver sends while
//! the title sequence plays, held to a digest that was taken when the stream
//! agreed with a capture of the original driver on every one of its writes.
//!
//! The intro does not play one song through. It plays `zoff02` and switches
//! to `zoff14`, `zoff13` and `zoff01` as its scenes change, each switch
//! stopping the song before (`0x137BF` → `0x12A3F`) with the driver's state
//! kept between them. Each song runs here to the last complete sequencer
//! callback before its switch; the cuts are event boundaries, not delays
//! fitted to a timing.
//!
//! Compared from the first key-off on, because what comes before it is the
//! driver's reset image, which the capture holds from wherever recording
//! started rather than from the driver's start.

use crate::audio::xmi_sequence::XmiSequence;
use crate::audio::{AilFm, load_game_data};
use motionvm_adgames_formats::gtl::{FmTables, Gtl};
use motionvm_adgames_formats::xmi::{MidiEvent, XmiSong};
use motionvm_adgames_testutil::digest::{Digest, Digests};

#[test]
fn the_intros_register_stream_is_the_one_the_original_driver_writes() {
    let Some(data) = load_game_data() else { return };
    let bank = Gtl::parse(data.files_bytes("sample.ad").unwrap()).unwrap();
    let tables = FmTables::from_driver(data.files_bytes("a32sbfm.dll").unwrap()).unwrap();
    let mut fm = AilFm::new(bank, tables);
    fm.log = Some(Vec::new());
    for (name, last_tick, writes_before_stop) in [
        ("zoff02.xmi", 931, 336),
        ("zoff14.xmi", 1163, 1919),
        ("zoff13.xmi", 2669, 5898),
        ("zoff01.xmi", 294, 6033),
    ] {
        let song = XmiSong::parse(data.files_bytes(name).unwrap()).unwrap();
        let mut sequence = XmiSequence::new(song);
        for tick in 0..=last_tick {
            sequence.advance(if tick == 0 { 0.0 } else { 1.0 }, &mut |event| {
                send(&mut fm, event);
            });
        }
        assert_eq!(fm.log.as_ref().unwrap().len(), writes_before_stop, "{name}");
        if name != "zoff01.xmi" {
            sequence.stop(&mut |event| send(&mut fm, event));
        }
    }
    let log = fm.log.as_ref().unwrap();
    let is_key_off =
        |&(register, value): &(u16, u8)| (0xB0..=0xB8).contains(&register) && value & 0x20 == 0;
    let start = log
        .iter()
        .position(is_key_off)
        .expect("the intro lets a note go");
    let stream = &log[start..];
    assert_eq!(stream.len(), 6022, "writes from the first key-off on");
    let mut digest = Digest::new();
    for &(register, value) in stream {
        digest.bytes(&register.to_le_bytes()).byte(value);
    }
    Digests::of(env!("CARGO_MANIFEST_DIR"), "crazy").check("intro_registers", digest.value());
}

/// Hands one MIDI event to the driver the way the sequencer's callback does.
fn send(fm: &mut AilFm, event: MidiEvent) {
    let channel = event.status & 0x0F;
    match event.status & 0xF0 {
        0x90 if event.data2 > 0 => fm.note_on(channel, event.data1, event.data2),
        0x80 | 0x90 => fm.note_off(channel, event.data1),
        0xC0 => fm.program(channel, event.data1),
        0xB0 => fm.control(channel, event.data1, event.data2),
        0xE0 => fm.bend(
            channel,
            u16::from(event.data1) | (u16::from(event.data2) << 7),
        ),
        _ => {}
    }
}
