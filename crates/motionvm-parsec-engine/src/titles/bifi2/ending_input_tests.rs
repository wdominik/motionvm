//! The credits' private-ring flush and own polls: XP01 `0x0DD42`,
//! `0x0DD5F`, `0x0DDB6`, and the nonzero exit test at `0x0DDD4`.

use super::*;
use crate::titles::bifi2::build::BUILD;

#[test]
fn a_pre_roll_key_is_flushed_and_a_post_flush_letter_ends_the_roll() {
    let Some(dir) = motionvm_parsec_testutil::gamedata_bifi2() else {
        return;
    };
    let image = Image::open(&dir, BUILD.program.0, BUILD.program.1).unwrap();
    let res = motionvm_parsec_formats::detect::resource_dir(&dir);
    let exit = Exit {
        res: &res,
        image: &image,
        pointer: BUILD.pointer,
        location: END,
        screen: draw::display(),
        dac: Palette::default(),
    };
    let mut credits = Credits::open(&exit).unwrap();
    credits.key(0x61);
    for _ in 0..5000 {
        assert!(credits.tick());
        if matches!(
            credits.stage,
            Stage::RollPause { .. } | Stage::RollHold { .. }
        ) {
            break;
        }
    }
    assert!(matches!(
        credits.stage,
        Stage::RollPause { .. } | Stage::RollHold { .. }
    ));
    assert!(
        credits.lib.keys.is_empty(),
        "the roll's flush discards the earlier key"
    );
    for _ in 0..20 {
        assert!(credits.tick());
        assert!(matches!(
            credits.stage,
            Stage::RollPause { .. } | Stage::RollHold { .. }
        ));
    }
    credits.key(0x61);
    for _ in 0..1000 {
        if !credits.tick() {
            return;
        }
    }
    panic!("a letter after the flush ends the credits");
}
