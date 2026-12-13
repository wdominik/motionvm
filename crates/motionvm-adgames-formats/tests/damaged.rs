//! Every reader, handed the shipped files cut short and with bytes changed,
//! answers with a value or an error and never unwinds.
//!
//! The game this file drives is Crazy Circus (adgames).

use std::panic::{AssertUnwindSafe, catch_unwind};

use motionvm_adgames_formats::archive::{Catalog, rsc_payload};
use motionvm_adgames_formats::bitmap::{image_at, read_bms};
use motionvm_adgames_formats::children::{ladder, mastermind, memory, mplay, puzzle};
use motionvm_adgames_formats::executable::{content, overlay, responses};
use motionvm_adgames_formats::font::Font;
use motionvm_adgames_formats::gtl::{FmTables, Gtl};
use motionvm_adgames_formats::le::LeImage;
use motionvm_adgames_formats::save::{SaveImage, SlotLabels};
use motionvm_adgames_formats::sound_ini::SoundIni;
use motionvm_adgames_formats::voc::VocSample;
use motionvm_adgames_formats::xmi::XmiSong;

/// A fixed sequence of numbers, so a failing variant is the same on every run.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next()).unwrap() % n.max(1)
    }
}

/// `data` cut at every length up to 512 and at 64 more spread over the rest,
/// then 300 copies with one to eight bytes changed, at `positions` when given.
fn variants(data: &[u8], seed: u64, positions: Option<std::ops::Range<usize>>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for len in 0..data.len().min(512) {
        out.push(data[..len].to_vec());
    }
    for step in 0..64 {
        out.push(data[..data.len() * step / 64].to_vec());
    }
    let mut rng = Lcg(seed);
    let range = positions.unwrap_or(0..data.len());
    for _ in 0..300 {
        let mut v = data.to_vec();
        for _ in 0..=rng.below(8) {
            let at = range.start + rng.below(range.len());
            v[at] = u8::try_from(rng.below(256)).unwrap();
        }
        out.push(v);
    }
    out
}

/// Runs `read` on every variant and names those it unwinds on. The panic
/// message of an expected unwind is kept off the output.
fn sweep(name: &str, variants: &[Vec<u8>], read: impl Fn(&[u8])) -> Vec<String> {
    static QUIET: std::sync::Once = std::sync::Once::new();
    QUIET.call_once(|| std::panic::set_hook(Box::new(|_| {})));
    variants
        .iter()
        .enumerate()
        .filter(|(_, v)| catch_unwind(AssertUnwindSafe(|| read(v))).is_err())
        .map(|(i, v)| format!("{name}: variant {i} ({} bytes)", v.len()))
        .collect()
}

/// The shipped file `name`, or `None` when there is no game data.
fn shipped(name: &str) -> Option<Vec<u8>> {
    let dir = motionvm_adgames_testutil::game_data()?;
    Some(std::fs::read(dir.join(name)).unwrap())
}

/// Fails with every unwind `failed` names.
fn refused(failed: &[String]) {
    assert!(
        failed.is_empty(),
        "{} unwinds:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

#[test]
fn the_archives_and_the_sounds_in_them_are_read_without_an_unwind() {
    let (Some(ndx), Some(toc), Some(rsc)) = (
        shipped("FILES.NDX"),
        shipped("FILES.TOC"),
        shipped("FILES.RSC"),
    ) else {
        return;
    };
    let files = Catalog::parse(&ndx, &toc).unwrap();
    let payload = |name: &str| rsc_payload(&rsc, files.find(name).unwrap().offset).unwrap();
    let mut failed = Vec::new();
    failed.extend(sweep("NDX", &variants(&ndx, 1, None), |v| {
        let _ = Catalog::parse(v, &toc);
    }));
    failed.extend(sweep("TOC", &variants(&toc, 2, None), |v| {
        let _ = Catalog::parse(&ndx, v);
    }));
    failed.extend(sweep("RSC", &variants(&rsc[..4096], 3, None), |v| {
        for record in files.toc().iter().take(4) {
            let _ = rsc_payload(v, *record);
        }
    }));
    failed.extend(sweep(
        "GTL",
        &variants(payload("sample.ad"), 4, None),
        |v| {
            let _ = Gtl::parse(v);
        },
    ));
    failed.extend(sweep(
        "driver",
        &variants(payload("a32sbfm.dll"), 5, None),
        |v| {
            let _ = FmTables::from_driver(v);
        },
    ));
    failed.extend(sweep(
        "XMI",
        &variants(payload("zoff01.xmi"), 6, None),
        |v| {
            let _ = XmiSong::parse(v);
        },
    ));
    let (Some(speech_ndx), Some(speech_toc), Some(speech_rsc)) = (
        shipped("SPEECH.NDX"),
        shipped("SPEECH.TOC"),
        shipped("SPEECH.RSC"),
    ) else {
        return;
    };
    let speech = Catalog::parse(&speech_ndx, &speech_toc).unwrap();
    let first = speech
        .toc()
        .iter()
        .copied()
        .find(|&o| o != u32::MAX)
        .unwrap();
    let voc = rsc_payload(&speech_rsc, first).unwrap();
    failed.extend(sweep("VOC", &variants(voc, 7, None), |v| {
        let _ = VocSample::parse(v);
    }));
    refused(&failed);
}

#[test]
fn the_pictures_and_the_fonts_are_read_without_an_unwind() {
    let (Some(font), Some(bms), Some(bitmaps)) = (
        shipped("CRAZY1.FNT"),
        shipped("CIRCUS.BMS"),
        shipped("BITMAPS.RSC"),
    ) else {
        return;
    };
    let mut failed = sweep("font", &variants(&font, 8, None), |v| {
        if let Ok(font) = Font::parse(v) {
            for ch in 0..=255 {
                for y in 0..32 {
                    for x in 0..32 {
                        let _ = font.glyph_pixel(ch, x, y);
                    }
                }
            }
        }
    });
    failed.extend(sweep("BMS", &variants(&bms, 9, None), |v| {
        let _ = read_bms(v);
    }));
    let offsets = read_bms(&bms).unwrap();
    let first = usize::try_from(offsets[0]).unwrap();
    let image = variants(&bitmaps[..first + 70_000], 10, Some(first..first + 16));
    failed.extend(sweep("bitmap", &image, |v| {
        if let Ok(image) = image_at(v, offsets[0]) {
            for y in 0..200 {
                for x in 0..320 {
                    let _ = image.pixel(x, y);
                }
            }
        }
    }));
    refused(&failed);
}

#[test]
fn the_saves_the_settings_and_the_construction_files_are_read_without_an_unwind() {
    let save = vec![0u8; motionvm_adgames_formats::save::BODY_LEN];
    let mut failed = sweep("save", &variants(&save, 12, None), |v| {
        let _ = SaveImage::decode(v);
    });
    failed.extend(sweep("labels", &variants(&[0u8; 110], 13, None), |v| {
        let _ = SlotLabels::decode(v);
    }));
    let (Some(ini), Some(tok), Some(lay)) = (
        shipped("SOUND.INI"),
        shipped("SUB4/POPCORN.TOK"),
        shipped("SUB4/POPCORN.LAY"),
    ) else {
        refused(&failed);
        return;
    };
    failed.extend(sweep("SOUND.INI", &variants(&ini, 11, None), |v| {
        let _ = SoundIni::parse(v);
    }));
    failed.extend(sweep("TOK", &variants(&tok, 14, None), |v| {
        let _ = mplay::Program::parse(v);
    }));
    failed.extend(sweep("LAY", &variants(&lay, 15, None), |v| {
        for count in [0, 1, 8, 40] {
            let _ = mplay::Layout::parse(v, count);
        }
    }));
    refused(&failed);
}

/// Every table the game reads out of `CRAZY.EXE`, from `image`.
fn game_tables(image: &[u8]) {
    if let Ok(image) = LeImage::parse(image) {
        let _ = overlay::Overlay::load(&image);
        let _ = overlay::load_hotspots(&image);
        let _ = overlay::load_types(&image);
        let _ = overlay::load_objects(&image);
        let _ = overlay::load_walk(&image);
        let _ = content::Content::read(&image);
        let _ = responses::DefaultResponses::load(&image);
    }
}

#[test]
fn the_games_program_is_read_without_an_unwind() {
    let Some(exe) = shipped("CRAZY.EXE") else {
        return;
    };
    // The headers anywhere in the first page, then the tables in the data.
    let headers: Vec<_> = variants(&exe, 16, Some(0..4096))
        .into_iter()
        .skip(512)
        .collect();
    let mut failed = sweep("CRAZY.EXE headers", &headers, game_tables);
    let data: Vec<_> = variants(&exe, 17, Some(0x5E000..exe.len()))
        .into_iter()
        .skip(576)
        .collect();
    failed.extend(sweep("CRAZY.EXE data", &data, game_tables));
    refused(&failed);
}

/// Every table the child program `which` reads out of its own image.
fn child_tables(which: &str, image: &[u8]) {
    let Ok(image) = LeImage::parse(image) else {
        return;
    };
    match which {
        "SUB1/VLADDER.EXE" => {
            let _ = ladder::BoardTables::read(&image);
            if let Ok(indices) = ladder::read_animation_indices(&image) {
                let _ = ladder::MotionTables::read(&image, indices);
            }
        }
        "SUB2/PUZZLE.EXE" => {
            let _ = puzzle::read_boards(&image);
        }
        "SUB3/MEMORY.EXE" => {
            if let Ok(initial) = memory::InitialTables::read(&image) {
                let _ = memory::Tables::read(&image, initial);
            }
        }
        "SUB7/MMIND.EXE" => {
            let _ = mastermind::Tables::read(&image);
        }
        _ => {
            let _ = mplay::verify_executable(&image);
            let _ = mplay::Tables::read(&image);
        }
    }
}

#[test]
fn the_child_programs_are_read_without_an_unwind() {
    let mut failed = Vec::new();
    for (seed, name) in (18..).zip([
        "SUB1/VLADDER.EXE",
        "SUB2/PUZZLE.EXE",
        "SUB3/MEMORY.EXE",
        "SUB7/MMIND.EXE",
        "SUB4/MPLAY.EXE",
    ]) {
        let Some(child) = shipped(name) else {
            return;
        };
        failed.extend(sweep(name, &variants(&child, seed, None), |v| {
            child_tables(name, v);
        }));
    }
    refused(&failed);
}
