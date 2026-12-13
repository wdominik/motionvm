//! Verifies Mplay records and behavior against the shipped files and the disassembly.

use super::*;
use data::{Belt, ComponentProgram, Configuration, Descriptor, Layout, Program, Wire};
use motionvm_adgames_testutil::game_data;

fn program(codes: &[&[u8]]) -> Program {
    Program {
        components: codes
            .iter()
            .map(|code| ComponentProgram {
                initial_pc: 0,
                descriptor: Descriptor::default(),
                code: code.to_vec(),
            })
            .collect(),
        configuration: Configuration {
            maximum_wires: 3,
            maximum_belts: 4,
            background_bitmap: 1,
            palette_name: [0; 80],
            left: 0,
            top: 0,
            right: 32,
            bottom: 20,
            tray_x: 23,
            tray_y: 3,
        },
        terminator: -1,
        trailing: Vec::new(),
    }
}
fn machine(program: &Program) -> Machine {
    Machine::new(
        program,
        Layout {
            wires: Vec::new(),
            belts: Vec::new(),
            occupancy: [0; 640],
            positions: vec![[10, 20]; program.components.len()],
            trailing: Vec::new(),
        },
    )
    .unwrap()
}
fn condition(opcode: u8, operands: &[i16], configure: impl FnOnce(&mut Machine)) -> bool {
    let mut code = vec![opcode];
    for value in operands {
        code.extend_from_slice(&value.to_le_bytes());
    }
    let program = program(&[&code, &[0]]);
    let mut machine = machine(&program);
    machine.program_counters[0] = 0;
    configure(&mut machine);
    let result = machine.condition(&program, 0).unwrap();
    assert_eq!(
        machine.program_counters[0],
        i32::try_from(code.len()).unwrap()
    );
    result
}

#[test]
fn all_shipping_tok_variants_and_raw_layout_records_load_without_rule_translation() {
    let Some(root) = game_data() else { return };
    let mut mini = None;
    for (variant, count, limits) in [
        (Variant::Popcorn, 18, [2, 1]),
        (Variant::Strudel, 33, [2, 5]),
        (Variant::Generator, 27, [0, 3]),
        (Variant::MiniJenny, 23, [0, 0]),
        (Variant::MiniFrank, 23, [0, 0]),
    ] {
        let assets = Assets::load(&root, variant).unwrap();
        assert_eq!(assets.program.components.len(), count);
        assert!(
            assets
                .program
                .components
                .iter()
                .all(|component| component.initial_pc == 1)
        );
        assert_eq!(
            [
                assets.program.configuration.maximum_wires,
                assets.program.configuration.maximum_belts
            ],
            limits
        );
        assert_eq!(assets.general_count, 13);
        assert_eq!(
            [
                assets.sprites[13].header.width,
                assets.sprites[13].header.height
            ],
            [0, 0]
        );
        assert!(assets.program.trailing.is_empty());
        let original = std::fs::read(
            root.join(variant.directory())
                .join(format!("{}.LAY", variant.basename())),
        )
        .unwrap();
        assert_eq!(assets.layout.encode().unwrap(), original);
        let machine = Machine::new(&assets.program, assets.layout.clone()).unwrap();
        assert_eq!(machine.program_counters[count - 1], 1);
        assert!(
            machine.program_counters[..count - 1]
                .iter()
                .all(|&pc| pc == -1)
        );
        assert!(machine.layout.wires.iter().all(|wire| wire.fixed == 1));
        assert!(machine.layout.belts.iter().all(|belt| belt.fixed == 1));
        assert_eq!(machine.descriptors[usize::from(data::WIRE_ITEM)].bitmap, -1);
        assert_eq!(machine.descriptors[usize::from(data::PEG_ITEM)].bitmap, -2);
        assert_eq!(machine.descriptors[usize::from(data::BELT_ITEM)].bitmap, -3);
        if variant == Variant::MiniJenny {
            mini = Some(assets.program);
        } else if variant == Variant::MiniFrank {
            assert_eq!(Some(assets.program), mini);
        }
    }
}

#[test]
fn unknown_statement_continues_and_zero_yields_after_consuming_one_byte() {
    let program = program(&[&[255, 0, 10, 3]]);
    let mut machine = machine(&program);
    let mut effects = Vec::new();
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 255);
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 0);
    assert_eq!(machine.program_counters[0], 2);
    assert_eq!(machine.success, 0);
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 10);
    assert_eq!(machine.success, 1);
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 0);
    assert_eq!(machine.program_counters[0], -1);
}

#[test]
fn coordinate_statements_wrap_dwords_and_keep_each_intermediate_bitmap_draw() {
    let code = [
        4, 1, 0, 5, 2, 0, 6, 0xff, 0xff, 7, 2, 0, 8, 1, 0, 9, 5, 0, 6, 7, 0, 1, 2, 0, 4, 1, 0, 1,
        3, 0, 3,
    ];
    let program = program(&[&code]);
    let mut machine = machine(&program);
    machine.positions[0] = [i32::MAX, i32::MAX];
    let mut effects = Vec::new();
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 4);
    assert_eq!(machine.positions[0][0], i32::MIN);
    while machine.statement(&program, 0, &mut effects).unwrap() != 0 {}
    assert_eq!(machine.positions[0], [8, 5]);
    assert_eq!(
        effects,
        [
            Effect::Draw {
                component: 0,
                bitmap: 2,
                position: [7, 5]
            },
            Effect::Draw {
                component: 0,
                bitmap: 3,
                position: [8, 5]
            }
        ]
    );
}

#[test]
fn jumps_yield_even_without_an_explicit_zero_and_false_condition_falls_through() {
    let program = program(&[&[14, 15, 10, 0, 9, 0, 10, 13, 6, 0, 3]]);
    let mut machine = machine(&program);
    let mut effects = Vec::new();
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 0);
    assert_eq!(machine.program_counters[0], 9);
    machine.program_counters[0] = 0;
    machine.positions[0][0] = 11;
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 14);
    assert_eq!(machine.program_counters[0], 6);
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 10);
    assert_eq!(machine.statement(&program, 0, &mut effects).unwrap(), 0);
    assert_eq!(machine.program_counters[0], 6);
}

#[test]
fn statement_start_uses_inactive_test_and_frame_scheduler_follows_index_order() {
    let program = program(&[&[1, 1, 0, 3], &[2, 0, 0, 2, 2, 0, 3], &[1, 2, 0, 3]]);
    let mut machine = machine(&program);
    machine.program_counters.fill(-1);
    machine.program_counters[1] = 0;
    let first = machine.frame(&program).unwrap();
    assert_eq!(
        first,
        [
            Effect::Draw {
                component: 0,
                bitmap: 0,
                position: [10, 20]
            },
            Effect::Draw {
                component: 2,
                bitmap: 2,
                position: [10, 20]
            }
        ]
    );
    assert_eq!(machine.program_counters[0], 0);
    assert_eq!(machine.program_counters[2], -1);
    assert_eq!(
        machine.frame(&program).unwrap()[0],
        Effect::Draw {
            component: 0,
            bitmap: 1,
            position: [10, 20]
        }
    );
}

#[test]
fn hidden_component_does_not_execute_but_moving_offscreen_does_not_abort_its_current_statement_run()
{
    let program = program(&[&[6, 0xff, 0xff, 10, 11, 0]]);
    let mut machine = machine(&program);
    machine.positions[0] = [-1, 20];
    assert!(machine.frame(&program).unwrap().is_empty());
    assert_eq!(machine.program_counters[0], 0);
    machine.positions[0] = [0, 0];
    assert!(machine.frame(&program).unwrap().is_empty());
    assert_eq!([machine.success, machine.failure], [1, 1]);
    assert_eq!(machine.positions[0][0], -1);
}

#[test]
fn connection_conditions_cover_all_activity_and_belt_orientation_cases() {
    for opcode in 0..=11 {
        for active in [false, true] {
            for crossed in [0, 0x80] {
                for reversed in [false, true] {
                    let pair = if reversed { [1, 0] } else { [0, 1] };
                    let actual = condition(opcode, &[1], |machine| {
                        machine.program_counters[1] = if active { 7 } else { -1 };
                        machine.layout.wires.push(Wire {
                            components: pair,
                            connectors: [-1; 2],
                            fixed: 0xff,
                            waypoints: [[-1; 2]; 4],
                            reserved: 0,
                        });
                        machine.layout.belts.push(Belt {
                            components: pair,
                            connectors: [-1; 2],
                            fixed: 0xff,
                            crossed,
                        });
                    });
                    let expected = match opcode {
                        0 | 3 => active,
                        1 | 4 => !active,
                        2 | 5 => true,
                        6 => crossed == 0 && active,
                        7 => crossed == 0 && !active,
                        8 => crossed == 0,
                        9 => crossed != 0 && active,
                        10 => crossed != 0 && !active,
                        11 => crossed != 0,
                        _ => unreachable!(),
                    };
                    assert_eq!(
                        actual, expected,
                        "condition {opcode}, active {active}, crossed {crossed}"
                    );
                }
            }
        }
    }
    for opcode in 0..=13 {
        assert!(!condition(opcode, &[2], |_| {}));
    }
    assert!(condition(12, &[1], |machine| machine.program_counters[1] = -1));
    assert!(condition(13, &[1], |machine| machine.program_counters[1] = 0));
}

#[test]
fn coordinate_conditions_preserve_immediate_left_operand_and_wrapping_relative_difference() {
    assert!(condition(14, &[-300, 700, 1], |machine| machine
        .positions[1] =
        [-300, 700]));
    assert!(!condition(14, &[-300, 700, 1], |machine| machine
        .positions[1] =
        [-300, 701]));
    for opcode in 15..=22 {
        let expected = matches!(opcode, 16 | 17 | 20 | 21);
        assert_eq!(
            condition(opcode, &[-2], |machine| machine.positions[0] = [-3, -3]),
            expected,
            "condition {opcode}"
        );
    }
    for opcode in 23..=30 {
        let expected = matches!(opcode, 24 | 25 | 28 | 29);
        assert_eq!(
            condition(opcode, &[2, 1], |machine| {
                machine.positions[0] = [i32::MAX; 2];
                machine.positions[1] = [i32::MIN; 2];
            }),
            expected,
            "condition {opcode}"
        );
    }
    assert!(!condition(255, &[], |_| {}));
}

#[test]
fn connector_and_speaker_statements_preserve_widths_and_sound_order() {
    let program = program(&[&[
        15, 3, 0xfe, 0xff, 0xff, 0x7f, 16, 1, 0, 0x80, 2, 0, 12, 1, 0, 12, 4, 0, 12, 0, 0, 12,
        0xff, 0xff, 0,
    ]]);
    let mut machine = machine(&program);
    let effects = machine.frame(&program).unwrap();
    assert_eq!(machine.descriptors[0].wire_connectors[3], [-2, 32767]);
    assert_eq!(machine.descriptors[0].belt_connectors[1], [-32768, 2]);
    assert_eq!(
        effects,
        [
            Effect::Speaker(500),
            Effect::Speaker(2000),
            Effect::Speaker(0)
        ]
    );
}

#[test]
fn line_omits_first_pixel_rejects_outside_endpoints_and_uses_half_major_tie() {
    let mut frame = Framebuffer::new();
    render::line(&mut frame, [1, 1], [5, 3], 7);
    let points: Vec<_> = (0..8)
        .flat_map(|x| (0..8).map(move |y| (x, y)))
        .filter(|&(x, y)| frame.pixels[Framebuffer::ofs(x, y).unwrap()] == 7)
        .collect();
    assert_eq!(points, [(2, 2), (3, 2), (4, 3), (5, 3)]);
    render::line(&mut frame, [1, 1], [1, 1], 9);
    assert_eq!(frame.pixels[201], 0);
    let saved = frame.pixels;
    render::line(&mut frame, [-1, 0], [5, 0], 4);
    assert_eq!(frame.pixels, saved);
}

fn input(x: i32, y: i32, buttons: u16) -> Input {
    Input {
        mouse_x: x,
        mouse_y: y,
        buttons,
        ..Input::default()
    }
}
fn started(variant: Variant, now: u32) -> Option<Box<Mplay>> {
    let mut game = Mplay::load(&game_data()?, variant).unwrap();
    game.frame(now, input(0, 0, 0)).unwrap();
    game.frame(now, input(255, 155, 1)).unwrap();
    assert!(game.running);
    assert_eq!(game.phase, MplayPhase::PublishMain);
    game.frame(now, input(255, 155, 0)).unwrap();
    Some(Box::new(game))
}

#[test]
fn simulation_executes_once_then_waits_for_irq_deadline_and_real_retrace() {
    let Some(mut game) = started(Variant::Generator, 100) else {
        return;
    };
    assert_eq!(game.phase, MplayPhase::SimulationDelay { deadline: 107 });
    let pcs = game.machine.program_counters.clone();
    let published = game.published.pixels;
    let frames = game.published_frames;
    for now in 101..107 {
        game.poll(now, input(1, 1, 0)).unwrap();
        game.frame(now, input(1, 1, 0)).unwrap();
        assert_eq!(game.machine.program_counters, pcs);
        assert_eq!(game.published.pixels, published);
    }
    game.poll(107, input(1, 1, 0)).unwrap();
    assert_eq!(game.phase, MplayPhase::PublishMain);
    assert_eq!(game.published_frames, frames);
    game.frame(107, input(1, 1, 0)).unwrap();
    assert_eq!(game.published_frames, frames + 1);
    assert_eq!(game.phase, MplayPhase::SimulationDelay { deadline: 114 });
}

#[test]
fn simulation_wait_keeps_cached_mouse_and_signed_wrap_comparison() {
    let Some(mut game) = started(Variant::Generator, 100) else {
        return;
    };
    let cached = game.mouse;
    game.poll(101, input(17, 19, 1)).unwrap();
    assert_eq!(game.mouse, cached);
    assert_eq!(game.buttons, 0);
    assert_eq!(game.phase, MplayPhase::SimulationDelay { deadline: 107 });
    let Some(game) = started(Variant::Generator, u32::try_from(i32::MAX).unwrap() - 3) else {
        return;
    };
    assert_eq!(game.phase, MplayPhase::PublishMain);
}

#[test]
fn escape_during_simulation_waits_for_publication_and_held_key_release_then_restores_editor() {
    let Some(mut game) = started(Variant::Generator, 100) else {
        return;
    };
    let saved = Machine::new(&game.assets.program, game.assets.layout.clone()).unwrap();
    let held = Input {
        held: KeyState {
            escape: true,
            ..KeyState::default()
        },
        pressed: KeyState {
            escape: true,
            ..KeyState::default()
        },
        ..input(0, 0, 0)
    };
    game.poll(101, held).unwrap();
    assert!(game.running);
    game.frame(107, held).unwrap();
    assert_eq!(game.phase, MplayPhase::KeyRelease);
    game.poll(108, input(0, 0, 0)).unwrap();
    assert!(!game.running);
    assert_eq!(game.phase, MplayPhase::PublishMain);
    assert_eq!(game.machine.positions, saved.positions);
    assert_eq!(game.machine.descriptors, saved.descriptors);
}

#[test]
fn unmodified_shipping_constructions_execute_source_programs_without_spurious_success_or_sound() {
    for variant in [
        Variant::Popcorn,
        Variant::Strudel,
        Variant::Generator,
        Variant::MiniJenny,
        Variant::MiniFrank,
    ] {
        let Some(mut game) = started(variant, 0) else {
            return;
        };
        for now in 1..1000 {
            assert_eq!(game.frame(now, input(0, 0, 0)).unwrap(), None);
            if !game.running {
                break;
            }
        }
        assert_eq!(game.machine.success, 0);
        assert!(game.take_speaker_events().is_empty());
    }
}

fn click(game: &mut Mplay, now: &mut u32, x: i32, y: i32) {
    for buttons in [1, 0, 0] {
        assert_eq!(game.frame(*now, input(x, y, buttons)).unwrap(), None);
        *now += 1;
    }
}

#[test]
fn generator_solution_from_tok_conditions_wins_through_actual_mouse_construction() {
    let Some(root) = game_data() else { return };
    let mut game = Mplay::load(&root, Variant::Generator).unwrap();
    let mut now = 0;
    // TOK26+4/+12 require component25 at (-10,0) from component26.
    // TOK16+22/+30 require component14 at (-10,20) from component16.
    click(&mut game, &mut now, 242, 32);
    assert_eq!(game.editor.held, 14);
    click(&mut game, &mut now, 170, 90);
    assert_eq!(game.machine.positions[14], [170, 90]);
    assert_eq!(game.editor.held, -1);
    click(&mut game, &mut now, 242, 32);
    assert_eq!(game.editor.held, 25);
    click(&mut game, &mut now, 180, 130);
    assert_eq!(game.machine.positions[25], [180, 130]);
    // TOK23+4, TOK21+7, TOK20+4 require these inactive belt endpoints.
    for (start, end, pair) in [
        ([156, 96], [121, 101], [23, 21]),
        ([116, 96], [126, 66], [21, 18]),
        ([81, 141], [85, 95], [20, 19]),
    ] {
        click(&mut game, &mut now, 242, 32);
        assert_eq!(game.editor.held, i32::from(data::BELT_ITEM));
        click(&mut game, &mut now, start[0], start[1]);
        assert_eq!(game.editor.belt_active, 1);
        click(&mut game, &mut now, end[0], end[1]);
        assert_eq!(game.editor.belt_active, 0);
        assert_eq!(game.machine.layout.belts.last().unwrap().components, pair);
    }
    assert_eq!(game.machine.remaining_belts, 0);
    click(&mut game, &mut now, 255, 155);
    assert!(game.running);
    let mut result = None;
    while now < 20_000 && result.is_none() {
        result = game.frame(now, input(0, 0, 0)).unwrap();
        assert!(
            game.running,
            "generator returned to construction with a bytecode failure"
        );
        now += 1;
    }
    assert_eq!(result, Some(11));
    assert!(game.take_speaker_events().is_empty());
}

#[test]
fn strudel_source_chain_and_ball_route_win_through_actual_mouse_construction() {
    let Some(root) = game_data() else { return };
    let mut game = Mplay::load(&root, Variant::Strudel).unwrap();
    let mut now = 0;
    // TOK32 routes the ball through ramp14 and the side of wheel31, then
    // starts component3 above lever24. TOK20/22 encode the other positions.
    for (component, position) in [
        (14, [50, 50]),
        (20, [160, 100]),
        (22, [110, 150]),
        (31, [50, 70]),
    ] {
        click(&mut game, &mut now, 242, 32);
        assert_eq!(game.editor.held, component);
        click(&mut game, &mut now, position[0], position[1]);
        assert_eq!(game.editor.held, -1, "component {component} was not placed");
        assert_eq!(
            game.machine.positions[usize::try_from(component).unwrap()],
            position
        );
    }
    // The source branches require each next machine to be connected and idle.
    for (start, end, pair) in [
        ([50, 80], [100, 50], [31, 30]),
        ([95, 45], [120, 60], [30, 29]),
        ([115, 55], [115, 155], [29, 22]),
        ([180, 150], [165, 105], [22, 20]),
        ([190, 100], [205, 85], [20, 19]),
    ] {
        click(&mut game, &mut now, 242, 32);
        assert_eq!(game.editor.held, i32::from(data::BELT_ITEM));
        click(&mut game, &mut now, start[0], start[1]);
        assert_eq!(game.editor.belt_active, 1);
        click(&mut game, &mut now, end[0], end[1]);
        assert_eq!(game.editor.belt_active, 0);
        assert_eq!(game.machine.layout.belts.last().unwrap().components, pair);
    }
    click(&mut game, &mut now, 255, 155);
    let mut result = None;
    while now < 50_000 && result.is_none() {
        result = game.frame(now, input(0, 0, 0)).unwrap();
        assert!(
            game.running,
            "strudel reached a bytecode failure at tick {now}"
        );
        now += 1;
    }
    assert_eq!(result, Some(11));
}

#[test]
fn popcorn_original_program_wins_with_valid_placement_wire_and_uncrossed_belt() {
    let Some(root) = game_data() else { return };
    let mut game = Mplay::load(&root, Variant::Popcorn).unwrap();
    let mut now = 0;
    for (component, position) in [(9, [60, 100]), (10, [80, 60]), (16, [70, 40])] {
        click(&mut game, &mut now, 242, 32);
        assert_eq!(game.editor.held, component);
        click(&mut game, &mut now, position[0], position[1]);
        assert_eq!(game.editor.held, -1);
        assert_eq!(
            game.machine.positions[usize::try_from(component).unwrap()],
            position
        );
    }
    click(&mut game, &mut now, 242, 32);
    assert_eq!(game.editor.held, i32::from(data::BELT_ITEM));
    click(&mut game, &mut now, 81, 67);
    assert_eq!(game.editor.belt_active, 1);
    click(&mut game, &mut now, 65, 105);
    assert_eq!(game.editor.belt_active, 0);
    assert_eq!(game.machine.layout.belts[0].components, [10, 9]);
    assert_eq!(game.machine.layout.belts[0].crossed, 0);
    click(&mut game, &mut now, 242, 32);
    assert_eq!(game.editor.held, i32::from(data::WIRE_ITEM));
    click(&mut game, &mut now, 73, 58);
    assert_eq!(game.editor.wire_active, 1);
    click(&mut game, &mut now, 70, 66);
    assert_eq!(game.editor.wire_active, 0);
    assert_eq!(game.machine.layout.wires[1].components, [16, 15]);
    click(&mut game, &mut now, 255, 155);
    let mut result = None;
    while now < 10_000 && result.is_none() {
        result = game.frame(now, input(0, 0, 0)).unwrap();
        assert!(game.running, "popcorn reached a bytecode failure");
        now += 1;
    }
    assert_eq!(result, Some(11));
}

#[test]
fn both_mini_actor_variants_win_using_the_source_relative_position_conditions() {
    let Some(root) = game_data() else { return };
    for variant in [Variant::MiniJenny, Variant::MiniFrank] {
        let mut game = Mplay::load(&root, variant).unwrap();
        let mut now = 0;
        // TOK22 needs two consecutive 20-pixel ramps before its relative
        // (-34,+20) approach to19; TOK19/11/14/20 fix the remaining placements.
        for (component, position) in [
            (9, [150, 140]),
            (10, [130, 120]),
            (11, [120, 100]),
            (14, [180, 90]),
            (19, [90, 120]),
            (20, [70, 30]),
        ] {
            click(&mut game, &mut now, 242, 32);
            assert_eq!(game.editor.held, component);
            click(&mut game, &mut now, position[0], position[1]);
            assert_eq!(
                game.editor.held, -1,
                "{variant:?} component {component} was not placed"
            );
            assert_eq!(
                game.machine.positions[usize::try_from(component).unwrap()],
                position
            );
        }
        click(&mut game, &mut now, 255, 155);
        let mut result = None;
        while now < 20_000 && result.is_none() {
            result = game.frame(now, input(0, 0, 0)).unwrap();
            assert!(
                game.running,
                "{variant:?} reached a bytecode failure at tick {now}"
            );
            now += 1;
        }
        assert_eq!(result, Some(11), "{variant:?}");
    }
}

#[test]
fn held_button_does_not_repeat_placement_and_occupied_cells_do_not_get_overwritten() {
    let Some(root) = game_data() else { return };
    let mut game = Mplay::load(&root, Variant::Generator).unwrap();
    let initial = game.machine.layout.occupancy;
    game.frame(0, input(242, 32, 1)).unwrap();
    assert_eq!(game.editor.held, 14);
    game.frame(1, input(170, 90, 1)).unwrap();
    assert_eq!(game.editor.held, 14);
    assert_eq!(game.machine.layout.occupancy, initial);
    game.frame(2, input(30, 30, 0)).unwrap();
    game.frame(3, input(30, 30, 1)).unwrap();
    assert_eq!(game.editor.held, 14);
    assert_eq!(game.machine.layout.occupancy, initial);
    game.frame(4, input(30, 30, 0)).unwrap();
    game.frame(5, input(30, 30, 2)).unwrap();
    assert_eq!(game.editor.held, -1);
    assert_eq!(game.machine.positions[14], [-1, -1]);
    assert_eq!(game.machine.layout.occupancy, initial);
    assert_eq!(game.machine.fixed_components[0], 1);
}

#[test]
fn belt_hotspot_bias_control_crossing_and_reverse_pick_cancel_match_original_records() {
    let Some(root) = game_data() else { return };
    let mut game = Mplay::load(&root, Variant::Generator).unwrap();
    let mut now = 0;
    // The initial third tray row is the belt supply, after components14/25.
    click(&mut game, &mut now, 242, 92);
    assert_eq!(game.editor.held, i32::from(data::BELT_ITEM));
    assert_eq!(game.machine.remaining_belts, 2);
    click(&mut game, &mut now, 161, 101);
    assert_eq!(
        game.editor.belt_active, 0,
        "start must apply the +5 hotspot bias"
    );
    assert_eq!(game.editor.held, i32::from(data::BELT_ITEM));
    click(&mut game, &mut now, 156, 96);
    assert_eq!(game.editor.belt_active, 1);
    for buttons in [1, 0, 0] {
        game.frame(
            now,
            Input {
                held: KeyState {
                    control: true,
                    ..KeyState::default()
                },
                ..input(121, 101, buttons)
            },
        )
        .unwrap();
        now += 1;
    }
    assert_eq!(game.editor.belt_active, 0);
    assert_eq!(game.machine.layout.belts[0].components, [23, 21]);
    assert_eq!(game.machine.layout.belts[0].crossed, 1);
    click(&mut game, &mut now, 161, 101);
    assert_eq!(game.editor.belt_active, 1);
    assert_eq!(game.machine.layout.belts[0].components, [21, -1]);
    game.frame(now, input(161, 101, 2)).unwrap();
    assert_eq!(game.editor.belt_active, 0);
    assert!(game.machine.layout.belts.is_empty());
    assert_eq!(game.machine.remaining_belts, 3);
}

#[test]
fn mouse_stop_has_two_distinct_publications_before_release_and_restores_the_snapshot() {
    let Some(mut game) = started(Variant::Generator, 100) else {
        return;
    };
    let initial = game.assets.layout.positions.clone();
    let frames = game.published_frames;
    game.poll(103, input(10, 20, 1)).unwrap();
    assert_eq!(game.phase, MplayPhase::SimulationDelay { deadline: 107 });
    game.frame(107, input(10, 20, 1)).unwrap();
    assert_eq!(game.phase, MplayPhase::PublishMain);
    assert_eq!(game.published_frames, frames + 1);
    game.frame(108, input(10, 20, 1)).unwrap();
    assert_eq!(game.phase, MplayPhase::PublishStop);
    assert_eq!(game.published_frames, frames + 2);
    game.frame(109, input(10, 20, 1)).unwrap();
    assert_eq!(game.phase, MplayPhase::MouseRelease);
    assert_eq!(game.published_frames, frames + 3);
    assert!(game.running);
    game.poll(110, input(13, 17, 0)).unwrap();
    assert_eq!(game.phase, MplayPhase::PublishMain);
    assert!(!game.running);
    assert_eq!(&game.machine.positions[..initial.len()], initial);
    assert_eq!(game.editor.previous_buttons, 0);
}

#[test]
fn original_generator_failure_resets_the_editor_instead_of_returning_a_fake_loss() {
    let Some(mut game) = started(Variant::Generator, 0) else {
        return;
    };
    for now in 1..1000 {
        assert_eq!(game.frame(now, input(0, 0, 0)).unwrap(), None);
        if !game.running {
            break;
        }
    }
    assert!(!game.running);
    assert_eq!([game.machine.success, game.machine.failure], [0, 0]);
    assert_eq!(game.machine.program_counters[26], 1);
    assert_eq!(&game.machine.positions[..27], game.assets.layout.positions);
    assert_eq!(game.phase, MplayPhase::PublishMain);
}

#[test]
fn editor_escape_returns_cancel_without_fade_or_extra_publication() {
    let Some(root) = game_data() else { return };
    let mut game = Mplay::load(&root, Variant::MiniJenny).unwrap();
    let escape = Input {
        pressed: KeyState {
            escape: true,
            ..KeyState::default()
        },
        ..Input::default()
    };
    assert_eq!(game.poll(0, escape).unwrap(), Some(13));
    assert_eq!(game.published_frames, 0);
    assert_eq!(game.palette(), &game.assets.palette);
}
