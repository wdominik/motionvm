//! Ordinary evidence board: entry/click `0x39F40`, frame `0x3ADB4`.
//! Original saved tables are accessed through their canonical flag bytes.

use crate::board::{get, set, table};
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::signed_tick_before;
use crate::{Error, Result, dialogue};

/// `D[6977E]`: Result clear deadline slot.
const RESULT_CLEAR_TIMER: usize = 1;

/// `D[69782]`: First helper scene deadline slot.
const FIRST_HELPER_SCENE_TIMER: usize = 2;

/// `D[69786]`: Second helper scene deadline slot.
const SECOND_HELPER_SCENE_TIMER: usize = 3;

/// `D[6978A]`: Helper clear deadline slot.
const HELPER_CLEAR_TIMER: usize = 4;

/// `D[6978E]`: Evaluation button deadline slot.
const EVALUATION_BUTTON_TIMER: usize = 5;

/// `D[6910E]`: Byte count of correctly solved suspect pairs on the ordinary board.
const BOARD_SOLVED_COUNT: usize = 0x23E;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        return enter(game);
    }
    match (slot, cursor) {
        (0 | 1, 7) => next_suspect(game)?,
        (2, 7) => next_statement(game)?,
        (2, 6) => place_statement(game)?,
        (3, 7) => next_item(game),
        (3, 6) => place_item(game)?,
        (6, 6) => evaluate(game)?,
        (7, 6) => {
            game.scene.hide_object(0x29);
            game.scene.hide_object(0x2A);
            set(game, 0x68F90, 0);
            game.flags[flags::BOARD_ITEM_VISIBLE] = 0;
            game.enter_location(19)?;
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) -> Result<()> {
    if game.flags[flags::FINAL_BOARD_ACTIVE] != 0 {
        for object in 0..40 {
            game.scene.hide_object(object);
        }
        for slot in 0..6 {
            game.scene.disable_slot(slot);
        }
        game.scene.show_object(0x3B);
        game.input.cursor = 2;
        for object in 0x37..=0x3A {
            game.scene.place_xy(object, 3, 113);
            game.scene.hide_object(object);
        }
        game.room.board.score = 0;
        return Ok(());
    }
    refresh_limits(game);
    game.flags[flags::BOARD_ITEM_VISIBLE] = 1;
    game.input.cursor = 7;
    if game.flags[flags::BOARD_INITIAL_SELECTION] != 0 {
        for index in 0..=game.room.board.suspect_limit {
            if game.flags[flags::STREET_SUSPECT + crate::num::index(index)] != 0 {
                game.scene.show_object(table(game, 0x6914C, index)?);
                game.scene.show_object(table(game, 0x69174, index)?);
                set(game, 0x69264, index);
                break;
            }
        }
        for index in 0..=game.room.board.statement_limit {
            if game.flags[flags::STREET_STATEMENT + crate::num::index(index)] != 0 {
                let object = table(game, 0x6919C, index)?;
                game.scene.place_xy(object, 119, 22);
                game.scene.show_object(object);
                set(game, 0x69268, index);
                break;
            }
        }
        game.flags[flags::BOARD_INITIAL_SELECTION] = 0;
    }
    for object in 0x28..=0x2A {
        game.scene.hide_object(object);
    }
    for index in 0u16..10 {
        if game.flags[flags::FIRST_SUSPECT_SOLVED + usize::from(index) * 2] != 0 {
            game.scene
                .hide_object(table(game, 0x6914C, i32::from(index))?);
            game.scene
                .hide_object(table(game, 0x69174, i32::from(index))?);
        }
    }
    for item in 11u16..=83 {
        if game.items.cursors[usize::from(item)] == 1 {
            game.flags[flags::BOARD_ITEM_VISIBLE] = 1;
            set(game, 0x68F90, i32::from(item));
            break;
        }
    }
    if game.flags[flags::CHAPTER] == 1 && game.flags[flags::PIG_COUNT] == 4 {
        game.flags[flags::PIG_COUNT] = 5;
        game.room.deadlines[FIRST_HELPER_SCENE_TIMER] = game.clock.ticks.wrapping_add(40);
    } else {
        hide_heads(game);
    }
    Ok(())
}

fn refresh_limits(game: &mut Game) {
    for index in 0u16..10 {
        if game.flags[flags::STREET_SUSPECT + usize::from(index)] != 0 {
            game.room.board.suspect_limit = i32::from(index);
        }
    }
    for index in 0u16..12 {
        if game.flags[flags::STREET_STATEMENT + usize::from(index)] != 0 {
            game.room.board.statement_limit = i32::from(index);
        }
    }
    for index in 11u16..=83 {
        if game.items.cursors[usize::from(index)] == 1 {
            game.room.board.item_limit = i32::from(index);
        }
    }
}

fn next_suspect(game: &mut Game) -> Result<()> {
    let old = get(game, 0x69264);
    let objects = if old == 99 {
        [99, 99]
    } else {
        [table(game, 0x6914C, old)?, table(game, 0x69174, old)?]
    };
    let next = if old.wrapping_add(1) > game.room.board.suspect_limit {
        0
    } else {
        old.wrapping_add(1)
    };
    set(game, 0x69264, next);
    for index in next..10 {
        if game.flags[flags::FIRST_SUSPECT_SOLVED + crate::num::sign_extended_index(index) * 2] == 0
            && game.flags[flags::STREET_SUSPECT + crate::num::sign_extended_index(index)] != 0
        {
            if objects[0] != 99 {
                for object in objects {
                    game.scene.hide_object(object);
                }
            }
            game.scene.show_object(table(game, 0x6914C, index)?);
            game.scene.show_object(table(game, 0x69174, index)?);
            set(game, 0x69264, index);
            break;
        }
    }
    Ok(())
}

fn next_statement(game: &mut Game) -> Result<()> {
    let old_index = get(game, 0x69268);
    let old = if old_index == 99 {
        99
    } else {
        table(game, 0x6919C, old_index)?
    };
    let next = if old_index.wrapping_add(1) > game.room.board.statement_limit {
        0
    } else {
        old_index.wrapping_add(1)
    };
    set(game, 0x69268, next);
    for index in next..12 {
        let object = table(game, 0x6919C, index)?;
        if object == 99
            || game.flags[flags::STREET_STATEMENT + crate::num::sign_extended_index(index)] == 0
            || [get(game, 0x69270), get(game, 0x69274)].contains(&object)
        {
            continue;
        }
        if old != 99 && ![get(game, 0x69270), get(game, 0x69274)].contains(&old) {
            game.scene.hide_object(old);
        }
        game.scene.place_xy(object, 119, 22);
        game.scene.show_object(object);
        set(game, 0x69268, index);
        break;
    }
    Ok(())
}

fn empty_side(game: &Game) -> Option<(u32, i32)> {
    if get(game, 0x69270) == 99 {
        Some((0x69270, 40))
    } else if get(game, 0x69274) == 99 {
        Some((0x69274, 128))
    } else {
        None
    }
}

fn place_statement(game: &mut Game) -> Result<()> {
    if let Some((side, x)) = empty_side(game) {
        let index = get(game, 0x69268);
        let object = table(game, 0x6919C, index)?;
        set(game, side, object);
        game.scene.place_xy(object, x, 108);
        let (kind, selected) = if side == 0x69270 {
            (0x69278, 0x6927C)
        } else {
            (0x69280, 0x69284)
        };
        set(game, kind, 0);
        set(game, selected, index);
        next_statement(game)?;
    }
    Ok(())
}

fn next_item(game: &mut Game) {
    game.room.board.item_scan = if game.room.board.item_scan >= game.room.board.item_limit {
        11
    } else {
        game.room.board.item_scan.wrapping_add(1)
    };
    for item in game.room.board.item_scan..=83 {
        if game.items.cursors[crate::num::sign_extended_index(item)] == 1 {
            game.flags[flags::BOARD_ITEM_VISIBLE] = 1;
            set(game, 0x68F90, item);
            game.room.board.item_scan = item;
            break;
        }
    }
    let next = get(game, 0x6926C).wrapping_add(1);
    set(
        game,
        0x6926C,
        if next > game.room.board.item_limit {
            0
        } else {
            next
        },
    );
}

fn place_item(game: &mut Game) -> Result<()> {
    let item = get(game, 0x68F90);
    let mut found = None;
    for index in 0..=game.room.board.clue_limit {
        if table(game, 0x6923C, index)? == item {
            found = Some(index);
            break;
        }
    }
    if let Some(index) = found {
        set(game, 0x6926C, index);
        if let Some((side, x)) = empty_side(game) {
            let object = table(game, 0x691CC, index)?;
            set(game, side, object);
            game.scene.place_xy(object, x, 108);
            game.scene.show_object(object);
            let (kind, selected) = if side == 0x69270 {
                (0x69278, 0x6927C)
            } else {
                (0x69280, 0x69284)
            };
            set(game, kind, 1);
            set(game, selected, index);
            next_item(game);
        }
    } else {
        // The fallback rasterizes the item immediately and disables its
        // source hotspot; no synthetic clue is added to the eight-row table.
        if let Some((side, _)) = empty_side(game) {
            set(game, side, 0);
            let (kind, mode) = if side == 0x69270 {
                (0x69278, 1)
            } else {
                (0x69280, 2)
            };
            set(game, kind, 1);
            game.flags[flags::BOARD_ITEM_POSITION] = mode;
        }
        game.scene.disable_slot(3);
        crate::board::draw_item(game, item)?;
    }
    Ok(())
}

fn evaluate(game: &mut Game) -> Result<()> {
    game.scene.show_object(0x28);
    game.room.deadlines[EVALUATION_BUTTON_TIMER] = game.clock.ticks.wrapping_add(10);
    let sides = [get(game, 0x69270), get(game, 0x69274)];
    if sides.contains(&99) {
        game.play_sfx(7);
        return Ok(());
    }
    let suspect = get(game, 0x69264);
    game.scene.enable_slot(3);
    game.flags[flags::BOARD_ITEM_POSITION] = 0;
    let expected = [
        table(game, 0x691EC, suspect * 2)?,
        table(game, 0x691EC, suspect * 2 + 1)?,
    ];
    let correct = sides == expected || sides == [expected[1], expected[0]];
    if correct {
        if (0..=8).contains(&game.room.board.removed_tail)
            && suspect == 9 - game.room.board.removed_tail
        {
            game.room.board.removed_tail += 1;
            game.room.board.suspect_limit = (suspect - 1).max(0);
            game.room.board.statement_limit = if suspect >= 3 {
                suspect + 1
            } else if suspect == 2 {
                2
            } else {
                0
            };
            game.room.board.clue_limit = (suspect - 3).max(0);
        }
        for (kind, index) in [(0x69278, 0x6927C), (0x69280, 0x69284)] {
            let base = if get(game, kind) == 0 {
                0x6919C
            } else {
                0x691CC
            };
            let index = u32::try_from(get(game, index))
                .map_err(|_| Error::format("negative board clue index"))?;
            set(game, base + index * 4, 99);
        }
        game.scene.show_object(0x2A);
        game.flags[BOARD_SOLVED_COUNT] = game.flags[BOARD_SOLVED_COUNT].wrapping_add(1);
        game.flags[flags::FIRST_SUSPECT_SOLVED + crate::num::sign_extended_index(suspect) * 2] = 1;
        game.room.deadlines[RESULT_CLEAR_TIMER] = game.clock.ticks.wrapping_add(35);
        let pairs = [
            (0xA24B0, 0xA24A4),
            (0xA24DC, 0xA24D0),
            (0xA2540, 0xA2534),
            (0xA25C0, 0xA25B4),
            (0xA2634, 0xA2628),
            (0xA26D0, 0xA26C4),
            (0xA2734, 0xA2728),
            (0xA27A4, 0xA2798),
            (0xA2814, 0xA2808),
            (0xA28B0, 0xA28A4),
        ];
        game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
        game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
        game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
        if let Some(&(text, voice)) = usize::try_from(suspect)
            .ok()
            .and_then(|index| pairs.get(index))
        {
            let text = dialogue::read_cstr(&game.data.exe, text);
            let voice = dialogue::read_cstr(&game.data.exe, voice);
            game.play_line(&voice, &text);
        }
        game.play_sfx(4);
        refresh_limits(game);
    } else {
        game.scene.show_object(0x29);
        game.room.deadlines[RESULT_CLEAR_TIMER] = game.clock.ticks.wrapping_add(35);
        game.play_sfx(5);
    }
    for (side, kind, index) in [(0x69270, 0x69278, 0x6927C), (0x69274, 0x69280, 0x69284)] {
        let object = get(game, side);
        if object != 99 {
            set(game, side, 99);
            set(game, kind, 99);
            set(game, index, 99);
            game.scene.hide_object(object);
        }
    }
    if correct {
        next_suspect(game)?;
    }
    Ok(())
}

fn hide_heads(game: &mut Game) {
    for object in [0x49, 0x4C, 0x5A, 0x5B, 0x5C, 0x5D] {
        game.scene.hide_object(object);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flags[flags::HELPER_CLEANUP] != 0 {
        for object in 0x48..=0x4E {
            game.scene.hide_object(object);
        }
        game.flags[flags::HELPER_CLEANUP] = 0;
    }
    if due(game, EVALUATION_BUTTON_TIMER) {
        game.scene.hide_object(0x28);
    }
    if due(game, RESULT_CLEAR_TIMER) {
        for object in 0x28..=0x2A {
            game.scene.hide_object(object);
        }
    }
    if due(game, FIRST_HELPER_SCENE_TIMER) {
        game.room.deadlines[SECOND_HELPER_SCENE_TIMER] = game.clock.ticks.wrapping_add(20);
        game.flags[flags::NARROW_DIALOGUE] = 1;
        for object in 0x5A..=0x5D {
            game.scene.place_xy(object, 100, 107);
        }
        game.scene
            .show_object(if game.actors.player_object_base == 0 {
                0x5A
            } else {
                0x5C
            });
        game.start_item(0x94);
    }
    if due(game, SECOND_HELPER_SCENE_TIMER) {
        game.flags[flags::HELPER_CLEANUP] = 1;
        game.room.deadlines[HELPER_CLEAR_TIMER] = game.clock.ticks.wrapping_add(20);
        game.flags[flags::NARROW_DIALOGUE] = 1;
        game.start_item(0x95);
    }
    if due(game, HELPER_CLEAR_TIMER) {
        game.set_scheduled_scene(0);
        hide_heads(game);
    }
    Ok(())
}

fn due(game: &mut Game, index: usize) -> bool {
    if game.room.deadlines[index] != 0
        && signed_tick_before(game.room.deadlines[index], game.clock.ticks)
    {
        game.room.deadlines[index] = 0;
        true
    } else {
        false
    }
}
