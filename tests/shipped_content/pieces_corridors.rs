//! Path scripts for the corridor pieces of the dungeon pool (`assets/rooms/room_112.ron` and on):
//! each script is played on the real `Player` by `tests/support/path.rs` on the shipped room, from
//! the arrival of a port to the other port and to every slot. Like the start pool's scripts these
//! name coordinates: a path needs them, and they are the room's own numbers read back from its file.
//! Enemies are not played by the replay, so a room with one proves the geometry here and the
//! enemy's timing in its own tests.
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::editor_files::read_document;
use hollow_steps::exit_arrival::arrival_next_to;
use hollow_steps::piece::{PieceRole, SlotKind};
use hollow_steps::player::PlayerConfig;
use hollow_steps::reach::Reach;
use hollow_steps::room::RoomEdge;
use macroquad::math::Vec2;

use crate::support::path::*;

/// The layout of `assets/rooms/room_<number>.ron`.
pub(crate) fn piece(number: u32) -> RoomLayout {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("rooms")
        .join(format!("room_{number}.ron"));
    read_document(&path)
        .unwrap_or_else(|e| panic!("room_{number}: {e}"))
        .layout
        .unwrap_or_else(|| panic!("room_{number} has no layout"))
}

/// Where a player lands coming in through exit `index` of `room`.
pub(crate) fn arrival(room: &RoomLayout, index: usize) -> Arrival {
    Arrival::At(arrival_next_to(room, index).expect("an arrival next to the exit"))
}

/// Ticks of walking that cover `px` at the shipped move speed.
pub(crate) fn ticks(px: f32) -> usize {
    use hollow_steps::timestep::FIXED_STEP_SECONDS;
    (px.abs() / (PlayerConfig::default().move_speed * FIXED_STEP_SECONDS)).round() as usize
}

/// A box a player's center must end in: `x`, `y` is the top left, in room coordinates.
pub(crate) fn stand(x: f32, y: f32, w: f32, h: f32) -> Target {
    Target::area(x, y, w, h)
}

/// The box a player's center is in while standing on a ledge: `x`, `w` along its top at height `top`.
pub(crate) fn on_ledge(x: f32, w: f32, top: f32) -> Target {
    stand(x + 8.0, top - 34.0, w - 16.0, 22.0)
}

/// The no-ability reach of the shipped player with no buff: what the rule "at most 80%" is of.
pub(crate) fn reach() -> Reach {
    Reach::of(&PlayerConfig::default())
}

mod long_drop {
    use super::*;

    const ROOM: u32 = 112;
    /// The ledges of the stack, top to bottom: `(x, top, width)`; the Left port sits on the first.
    const STACK: [(f32, f32, f32); 8] = [
        (0.0, 216.0, 288.0),
        (368.0, 336.0, 272.0),
        (0.0, 432.0, 304.0),
        (384.0, 540.0, 256.0),
        (0.0, 660.0, 288.0),
        (368.0, 756.0, 288.0),
        (0.0, 864.0, 304.0),
        (384.0, 972.0, 256.0),
    ];
    /// The risky side ledge that holds the slot: `(x, top, width)`.
    const SIDE: (f32, f32, f32) = (832.0, 216.0, 128.0);

    /// From the Left port down the whole stack: no jump anywhere, each lip is only walked off.
    fn descent() -> PathScript {
        PathScript::new([
            run_right(248),
            wait(60),
            run_left(205),
            wait(60),
            run_right(209),
            wait(60),
            run_left(245),
            wait(60),
            run_right(245),
            wait(60),
            run_left(205),
            wait(60),
            run_right(205),
            wait(60),
            run_right(158),
            wait(60),
            run_right(120),
        ])
    }

    /// The same stack climbed from the Right port: one jump per ledge, to the Left port.
    fn ascent() -> PathScript {
        PathScript::new([
            run_left(77),
            jump(90),
            run_left(160),
            wait(60),
            run_left(38),
            jump(30),
            run_left(100),
            wait(60),
            run_right(32),
            jump(30),
            run_right(100),
            wait(60),
            run_left(37),
            jump(40),
            run_left(100),
            wait(60),
            run_right(32),
            jump(50),
            run_right(100),
            wait(60),
            run_left(34),
            jump(30),
            run_left(80),
            wait(60),
            run_right(27),
            jump(20),
            run_right(80),
            wait(60),
            run_left(30),
            jump(40),
            run_left(100),
            wait(60),
            run_left(120),
        ])
    }

    /// The side ledge from the Left port: down to the second ledge, then the long hop east.
    fn to_the_slot_from_the_left() -> PathScript {
        PathScript::new([
            run_right(248),
            wait(60),
            run_right(76),
            jump(90),
            run_right(160),
            wait(60),
            run_left(21),
            wait(30),
        ])
    }

    /// The side ledge from the Right port: the ascent as far as the second ledge, the same hop.
    fn to_the_slot_from_the_right() -> PathScript {
        PathScript::new([
            run_left(77),
            jump(90),
            run_left(160),
            wait(60),
            run_left(38),
            jump(30),
            run_left(100),
            wait(60),
            run_right(32),
            jump(30),
            run_right(100),
            wait(60),
            run_left(37),
            jump(40),
            run_left(100),
            wait(60),
            run_right(32),
            jump(50),
            run_right(100),
            wait(60),
            run_left(34),
            jump(30),
            run_left(80),
            wait(60),
            run_right(27),
            jump(20),
            run_right(80),
            wait(60),
            run_right(111),
            jump(90),
            run_right(160),
            wait(60),
            run_left(21),
            wait(30),
        ])
    }

    /// Where a player stands to take the slot: on the side ledge, at the slot's x.
    fn at_the_slot(room: &RoomLayout) -> Target {
        let slot = room.slots[0].position;
        stand(slot.0 - 12.0, SIDE.1 - 48.0, 24.0, 48.0)
    }

    #[test]
    fn it_is_a_middle_piece_of_weight_three_with_one_any_slot() {
        let room = piece(ROOM);
        let piece = room.piece.expect("room_112 is a piece");
        assert_eq!(piece.role, PieceRole::Middle);
        assert_eq!(piece.weight, 3);
        assert_eq!(room.slots.len(), 1);
        assert_eq!(room.slots[0].kind, SlotKind::Any);
    }

    #[test]
    fn it_has_a_left_and_a_right_port_and_nothing_that_hurts_or_locks() {
        let room = piece(ROOM);
        let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
        assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
        assert!(room.exits.iter().all(|exit| exit.locked_by.is_none()));
        assert!(room.exits.iter().all(|exit| exit.door.is_none()));
        assert!(room.hazards.is_empty());
    }

    #[test]
    fn from_the_left_port_the_stack_is_walked_down_to_the_right_port() {
        let room = piece(ROOM);
        assert_reaches(&room, arrival(&room, 0), &descent(), Target::Exit(1));
    }

    #[test]
    fn from_the_spawn_the_stack_is_walked_down_to_the_right_port() {
        let room = piece(ROOM);
        // The spawn stands on the first ledge, a little east of the Left port's arrival.
        assert_eq!(room.spawn.1, STACK[0].1 - 24.0);
        let script = PathScript::new([
            run_right(248 - ticks(room.spawn.0 - 50.0)),
            wait(60),
            run_left(205),
            wait(60),
            run_right(209),
            wait(60),
            run_left(245),
            wait(60),
            run_right(245),
            wait(60),
            run_left(205),
            wait(60),
            run_right(205),
            wait(60),
            run_right(158),
            wait(60),
            run_right(120),
        ]);
        assert_reaches(&room, Arrival::Spawn, &script, Target::Exit(1));
    }

    #[test]
    fn from_the_right_port_the_stack_is_climbed_to_the_left_port() {
        let room = piece(ROOM);
        assert_reaches(&room, arrival(&room, 1), &ascent(), Target::Exit(0));
    }

    #[test]
    fn from_the_left_port_the_slot_is_reached_over_the_second_ledge() {
        let room = piece(ROOM);
        assert_reaches(
            &room,
            arrival(&room, 0),
            &to_the_slot_from_the_left(),
            at_the_slot(&room),
        );
    }

    #[test]
    fn from_the_right_port_the_slot_is_reached_over_the_second_ledge() {
        let room = piece(ROOM);
        assert_reaches(
            &room,
            arrival(&room, 1),
            &to_the_slot_from_the_right(),
            at_the_slot(&room),
        );
    }

    #[test]
    fn the_hop_to_the_side_ledge_has_a_window_of_nearly_forty_ticks() {
        // Hard but fair: take-off anywhere over the last 50 px of the second ledge lands on the
        // side ledge (a tick is about 1.8 px of walking).
        let room = piece(ROOM);
        let second = Arrival::At(Vec2::new(504.7, 312.0));
        for along in 62..=90 {
            let script = PathScript::new([run_right(along), jump(90), run_right(160), wait(60)]);
            if let Err(trace) =
                check_reaches(&room, second, &script, on_ledge(SIDE.0, SIDE.2, SIDE.1))
            {
                panic!("a take-off {along} ticks along the second ledge misses the side ledge:\n{trace}");
            }
        }
    }

    #[test]
    fn a_hop_too_early_falls_short_of_the_side_ledge() {
        let room = piece(ROOM);
        let second = Arrival::At(Vec2::new(504.7, 312.0));
        let script = PathScript::new([run_right(30), jump(90), run_right(160), wait(60)]);
        assert_blocked(&room, second, &script, on_ledge(SIDE.0, SIDE.2, SIDE.1));
    }

    #[test]
    fn the_side_ledge_cannot_be_reached_from_any_other_ledge() {
        // From the fourth ledge (324 px below it) a running jump does not get anywhere near.
        let room = piece(ROOM);
        let fourth = Arrival::At(Vec2::new(512.0, 516.0));
        for hold in [60, 90, 120] {
            let script = PathScript::new([run_right(70), jump(hold), run_right(200), wait(60)]);
            assert_blocked(&room, fourth, &script, on_ledge(SIDE.0, SIDE.2, SIDE.1));
        }
    }

    #[test]
    fn every_ledge_is_stood_on_going_up_and_going_down() {
        // The soft-lock check: both routes rest on every ledge of the stack.
        let room = piece(ROOM);
        for (name, arrival, script) in [
            ("down", arrival(&room, 0), descent()),
            ("up", arrival(&room, 1), ascent()),
        ] {
            let played = replay(&room, arrival, &script);
            for (index, (x, top, width)) in STACK.iter().enumerate() {
                let stood = played.samples.iter().any(|s| {
                    s.grounded
                        && (s.position.y - (top - 24.0)).abs() < 0.5
                        && s.position.x >= *x
                        && s.position.x <= x + width
                });
                assert!(
                    stood,
                    "going {name}, the player never stands on ledge {index}"
                );
            }
        }
    }

    /// A ledge as `(x, top, width)`.
    type Ledge = (f32, f32, f32);

    /// The stack's ledges read from the room, top first, and the side ledge.
    fn ledges(room: &RoomLayout) -> (Vec<Ledge>, Ledge) {
        let mut all: Vec<Ledge> = room.terrain.iter().map(|&(x, y, w, _)| (x, y, w)).collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
        let side = *all.iter().find(|l| l.0 >= 800.0).expect("a side ledge");
        let stack = all.into_iter().filter(|l| l.0 < 800.0).collect();
        (stack, side)
    }

    #[test]
    fn the_file_holds_the_ledges_the_scripts_assume() {
        let room = piece(ROOM);
        let (stack, side) = ledges(&room);
        assert_eq!(stack, STACK);
        assert_eq!(side, SIDE);
    }

    #[test]
    fn no_step_of_the_stack_is_more_than_80_percent_of_the_jump_height() {
        // The room is entered from the low port too, so every way up must need no ability.
        let room = piece(ROOM);
        let (stack, _) = ledges(&room);
        let limit = 0.8 * reach().jump_height;
        let mut levels: Vec<f32> = stack.iter().map(|l| l.1).collect();
        levels.push(room.floor_y);
        for pair in levels.windows(2) {
            let step = pair[1] - pair[0];
            assert!(step <= limit, "a step of {step} px is over {limit:.0} px");
        }
        // The largest, for the report.
        let largest = levels.windows(2).map(|p| p[1] - p[0]).fold(0.0, f32::max);
        assert_eq!(largest, 120.0);
    }

    #[test]
    fn no_gap_of_the_stack_is_more_than_80_percent_of_the_jump_distance() {
        let room = piece(ROOM);
        let (stack, _) = ledges(&room);
        let limit = 0.8 * reach().jump_distance;
        for pair in stack.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let gap = if a.0 + a.2 <= b.0 {
                b.0 - (a.0 + a.2)
            } else {
                a.0 - (b.0 + b.2)
            };
            assert!(gap > 0.0, "ledges overlap in x");
            assert!(gap <= limit, "a gap of {gap} px is over {limit:.0} px");
        }
    }

    #[test]
    fn the_side_ledge_hop_stays_inside_80_percent_on_both_axes() {
        let room = piece(ROOM);
        let (stack, side) = ledges(&room);
        let second = stack[1];
        let gap = side.0 - (second.0 + second.2);
        let rise = second.1 - side.1;
        assert_eq!((gap, rise), (192.0, 120.0));
        assert!(gap <= 0.8 * reach().jump_distance);
        assert!(rise <= 0.8 * reach().jump_height);
    }

    #[test]
    fn every_landing_is_in_sight_from_the_ledge_above() {
        // No blind drop: between each ledge's lip and the next one's, from head height above the
        // upper ledge down to the lower ledge's top, nothing solid is in the way.
        let room = piece(ROOM);
        let (stack, _) = ledges(&room);
        for pair in stack.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (left, right) = if a.0 + a.2 <= b.0 {
                (a.0 + a.2, b.0)
            } else {
                (b.0 + b.2, a.0)
            };
            let (top, bottom) = (a.1 - 48.0, b.1);
            for &(x, y, w, h) in &room.terrain {
                let overlaps = x < right && x + w > left && y < bottom && y + h > top;
                assert!(
                    !overlaps,
                    "terrain at ({x}, {y}) hides the landing at ({left}, {bottom})"
                );
            }
        }
    }

    #[test]
    fn the_slot_stands_on_the_side_ledge_and_the_coins_lead_to_it() {
        let room = piece(ROOM);
        let slot = room.slots[0].position;
        assert!(slot.0 >= SIDE.0 && slot.0 <= SIDE.0 + SIDE.2);
        assert!(
            (slot.1 - (SIDE.1 - 10.0)).abs() < 0.5,
            "the slot rests on the ledge top"
        );
        let nearest = room
            .items
            .iter()
            .map(|item| (item.position.0 - slot.0).abs())
            .fold(f32::MAX, f32::min);
        assert!(
            nearest <= 48.0,
            "the last coin is {nearest} px from the slot"
        );
        assert_eq!(room.items.len(), 5);
    }
}
