//! Path scripts for the gate pieces of the dungeon pool (`assets/rooms/room_118.ron` and on): each
//! piece asks the player for one thing, and each script is played on the real `Player` by
//! `tests/support/path.rs` on the shipped room. A gate is only a mark, so what these prove is the
//! mark: the script that crosses holding the ability, and the same script failing without it.
//! Like the corridor pieces' scripts they name coordinates, which are the room's own numbers read
//! back from its file.
use hollow_steps::ability::Ability;
use hollow_steps::editor::RoomLayout;
use hollow_steps::game::{VIEW_HEIGHT, VIEW_WIDTH};
use hollow_steps::gates::{Entrance, ExitRef};
use hollow_steps::item::{ITEM_SIZE, PICKUP_REACH};
use hollow_steps::piece::PieceRole;
use hollow_steps::room::RoomEdge;
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, piece, reach, ticks};
use crate::support::path::*;

const BODY: Vec2 = Vec2::new(32.0, 48.0);

/// Which of the room's coins a grounded player within `PICKUP_REACH` of (the shipped rule,
/// `item::within_reach`) takes while the script is played.
pub(crate) fn coins_taken(room: &RoomLayout, from: Arrival, script: &PathScript) -> Vec<bool> {
    let played = replay(room, from, script);
    room.items
        .iter()
        .map(|item| {
            let at = Vec2::new(item.position.0, item.position.1);
            played.samples.iter().any(|s| {
                let gap = ((at - s.position).abs() - (ITEM_SIZE + BODY) / 2.0).max(Vec2::ZERO);
                s.grounded && gap.length_squared() <= PICKUP_REACH * PICKUP_REACH
            })
        })
        .collect()
}

/// The gate marks of `room`: `(from, exit, needs)` with the exit's index in its list.
pub(crate) fn gates_of(room: &RoomLayout) -> Vec<(Entrance, usize, Vec<Ability>)> {
    room.gates
        .iter()
        .map(|gate| {
            let index = room
                .exits
                .iter()
                .position(|exit| ExitRef::of(exit) == gate.exit)
                .expect("a gate names an exit of its room");
            (gate.from, index, gate.needs.clone())
        })
        .collect()
}

mod wide_gap {
    use super::*;

    const ROOM: u32 = 118;
    /// The gap between the two platforms: the first x with no ground, and the first with ground again.
    const GAP: (f32, f32) = (736.0, 1184.0);
    /// The platforms' tops, level with each other.
    const TOP: f32 = 428.0;

    /// Run to the lip, jump, dash in the air and run on: the Left port to the Right port. `k` is
    /// how many px past the lip's start the run is cut (the jump leaves a little before the edge),
    /// `p` the ticks of flight before the dash.
    fn dash_right(start_x: f32, k: f32, p: usize) -> PathScript {
        PathScript::new([
            run_right(ticks(GAP.0 - start_x + k)),
            jump(170),
            run_right(p),
            dash(),
            run_right(600),
            wait(10),
        ])
        .with_ability(Ability::Dash)
    }

    fn dash_left(start_x: f32, k: f32, p: usize) -> PathScript {
        PathScript::new([
            run_left(ticks(start_x - GAP.1 + k)),
            jump(170),
            run_left(p),
            dash(),
            run_left(600),
            wait(10),
        ])
        .with_ability(Ability::Dash)
    }

    fn from(room: &RoomLayout, index: usize) -> f32 {
        match arrival(room, index) {
            Arrival::At(point) => point.x,
            Arrival::Spawn => room.spawn.0,
        }
    }

    #[test]
    fn it_is_a_middle_piece_of_weight_two_with_two_ports_and_no_slot() {
        let room = piece(ROOM);
        let mark = room.piece.expect("room_118 is a piece");
        assert_eq!(mark.role, PieceRole::Middle);
        assert_eq!(mark.weight, 2);
        assert!(room.slots.is_empty());
        let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
        assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
        assert!(room
            .exits
            .iter()
            .all(|e| e.locked_by.is_none() && e.door.is_none()));
        // Each port leads to a different room, so the piece links two neighbours, not one twice.
        assert_ne!(room.exits[0].target_room, room.exits[1].target_room);
    }

    #[test]
    fn it_is_about_two_views_wide_and_nothing_in_it_hurts() {
        let room = piece(ROOM);
        assert!(
            (1.8 * VIEW_WIDTH..=2.2 * VIEW_WIDTH).contains(&room.bounds.2),
            "{} px against a view of {VIEW_WIDTH}",
            room.bounds.2
        );
        assert!(room.hazards.is_empty(), "no hazard: a miss costs a climb");
    }

    #[test]
    fn the_gap_is_between_the_buffed_jump_and_the_dash_with_room_to_spare_each_side() {
        let room = piece(ROOM);
        let platforms: Vec<_> = room.terrain.iter().filter(|t| t.1 == TOP).collect();
        assert_eq!(platforms.len(), 2, "two platforms at one height");
        let gap = platforms[1].0 - (platforms[0].0 + platforms[0].2);
        assert_eq!((platforms[0].0 + platforms[0].2, platforms[1].0), GAP);
        // Without Dash: longer than the no-ability jump, even with every buff at its maximum
        // (389 px at the shipped numbers: the preview's ruler), and a clear margin over it.
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let buffed = hollow_steps::room_preview::Ruler::shipped(&assets)
            .expect("the shipped player numbers")
            .interval;
        assert!(buffed.needs_dash(gap), "{gap} px must need Dash");
        assert!(
            gap >= buffed.low() + 40.0,
            "{gap} px against {}",
            buffed.low()
        );
        // With Dash: shorter than the dash jump, by a margin a miss of a few ticks still clears.
        assert!(
            gap <= reach().dash_jump_distance - 40.0,
            "{gap} px against {}",
            reach().dash_jump_distance
        );
    }

    #[test]
    fn both_directions_are_marked_as_needing_dash_and_nothing_else_is() {
        let room = piece(ROOM);
        let gates = gates_of(&room);
        assert_eq!(gates.len(), 2, "one mark per direction");
        let mut exits: Vec<usize> = gates.iter().map(|g| g.1).collect();
        exits.sort_unstable();
        assert_eq!(exits, [0, 1], "one toward each port");
        for (from, _, needs) in &gates {
            assert_eq!(needs, &[Ability::Dash]);
            let Entrance::Arrival { room: source, .. } = from else {
                panic!("a gate comes in from a neighbour's exit");
            };
            // The mark's entrance is the arrival of the port on the other side.
            let port = gates.iter().find(|g| g.0 == *from).unwrap().1;
            assert_eq!(room.exits[1 - port].target_room, *source);
        }
    }

    #[test]
    fn from_the_left_port_a_dash_in_mid_jump_crosses_to_the_right_port() {
        let room = piece(ROOM);
        assert_blocked_without(
            &room,
            arrival(&room, 0),
            &dash_right(from(&room, 0), 12.0, 105),
            Target::Exit(1),
            Ability::Dash,
        );
    }

    #[test]
    fn from_the_right_port_a_dash_in_mid_jump_crosses_to_the_left_port() {
        let room = piece(ROOM);
        assert_blocked_without(
            &room,
            arrival(&room, 1),
            &dash_left(from(&room, 1), 12.0, 110),
            Target::Exit(0),
            Ability::Dash,
        );
    }

    #[test]
    fn the_dash_can_be_pressed_over_a_span_of_ticks_and_the_jump_left_a_few_px_early_or_late() {
        let room = piece(ROOM);
        for k in [-4.0, 4.0, 12.0, 20.0] {
            for p in [100, 110, 120, 130] {
                assert_reaches(
                    &room,
                    arrival(&room, 0),
                    &dash_right(from(&room, 0), k, p),
                    Target::Exit(1),
                );
                assert_reaches(
                    &room,
                    arrival(&room, 1),
                    &dash_left(from(&room, 1), k, p),
                    Target::Exit(0),
                );
            }
        }
    }

    #[test]
    fn a_jump_with_no_dash_does_not_get_across_from_either_port() {
        let room = piece(ROOM);
        for hold in [20, 60, 100, 140, 170, 220] {
            for k in [-8.0, 0.0, 8.0, 16.0, 24.0] {
                let right = PathScript::new([
                    run_right(ticks(GAP.0 - from(&room, 0) + k)),
                    jump(hold),
                    run_right(400),
                    wait(10),
                ]);
                assert_blocked(&room, arrival(&room, 0), &right, Target::Exit(1));
                let left = PathScript::new([
                    run_left(ticks(from(&room, 1) - GAP.1 + k)),
                    jump(hold),
                    run_left(400),
                    wait(10),
                ]);
                assert_blocked(&room, arrival(&room, 1), &left, Target::Exit(0));
            }
        }
    }

    #[test]
    fn a_miss_lands_on_the_floor_of_the_gap_and_costs_only_a_climb_back() {
        let room = piece(ROOM);
        // Fall in from the left lip, then climb out the way it came: the floor of the gap is a
        // walkable pit with a wall to hop on each side, no hazard (see the test above).
        let pit_x = (GAP.0 + GAP.1) / 2.0;
        let pit = Arrival::At(Vec2::new(pit_x, room.floor_y - 24.0));
        let to_left = PathScript::new([
            run_left(ticks(pit_x - (GAP.0 - 16.0))),
            jump(60),
            run_left(500),
            wait(10),
        ]);
        assert_reaches(&room, pit, &to_left, Target::Exit(0));
        let to_right = PathScript::new([
            run_right(ticks(GAP.1 + 16.0 - pit_x)),
            jump(60),
            run_right(500),
            wait(10),
        ]);
        assert_reaches(&room, pit, &to_right, Target::Exit(1));
    }

    /// The gate is a claim, not a wall (docs/gates.md: nothing enforces a gate in play): the floor
    /// of the gap is walkable, so a player with no ability can walk off the lip, cross the pit and
    /// climb out. This test records that on purpose, so the handoff's note about it stays true.
    #[test]
    fn a_player_with_no_dash_can_still_walk_down_into_the_pit_and_climb_out_the_far_side() {
        let room = piece(ROOM);
        let right = PathScript::new([
            run_right(ticks(GAP.1 - 16.0 - from(&room, 0) + 40.0)),
            run_right(30),
            jump(60),
            run_right(500),
            wait(10),
        ]);
        assert!(right.holds.abilities.is_empty());
        assert_reaches(&room, arrival(&room, 0), &right, Target::Exit(1));
        let left = PathScript::new([
            run_left(ticks(from(&room, 1) - (GAP.0 + 16.0) + 40.0)),
            run_left(30),
            jump(60),
            run_left(500),
            wait(10),
        ]);
        assert!(left.holds.abilities.is_empty());
        assert_reaches(&room, arrival(&room, 1), &left, Target::Exit(0));
    }

    #[test]
    fn the_coins_lie_on_the_two_lips_and_a_dash_crossing_takes_all_ten() {
        let room = piece(ROOM);
        assert_eq!(room.items.len(), 10);
        let left: Vec<_> = room.items.iter().filter(|i| i.position.0 < GAP.0).collect();
        let right: Vec<_> = room.items.iter().filter(|i| i.position.0 > GAP.1).collect();
        assert_eq!((left.len(), right.len()), (5, 5), "five on each lip");
        // Each coin is in reach of a player standing on a platform top.
        for coin in &room.items {
            let feet = TOP - BODY.y / 2.0;
            let gap = ((Vec2::new(coin.position.0, coin.position.1)
                - Vec2::new(coin.position.0, feet))
            .abs()
                - (ITEM_SIZE + BODY) / 2.0)
                .max(Vec2::ZERO);
            assert!(gap.length() <= PICKUP_REACH, "{:?}", coin.position);
        }
        // A crossing left to right takes the left lip's five on the run-up and the right lip's
        // five on the landing and the run-out.
        let script = dash_right(from(&room, 0), 12.0, 105);
        let taken = coins_taken(&room, arrival(&room, 0), &script);
        assert!(taken.iter().all(|t| *t), "{taken:?}");
        let script = dash_left(from(&room, 1), 12.0, 110);
        let taken = coins_taken(&room, arrival(&room, 1), &script);
        assert!(taken.iter().all(|t| *t), "{taken:?}");
    }
}

mod high_ledge {
    use super::*;
    use hollow_steps::room::RoomId;

    const ROOM: u32 = 119;
    /// The ledge: `x` of its face, its top, and the walk-up length from the arrival to the face.
    const FACE: f32 = 576.0;
    const TOP: f32 = 594.0;

    /// Jump from `back` px short of the ledge's face, press the air jump `delay` ticks later and
    /// run on: from the low port up onto the ledge and on to the high port. `h1`, `h2` are how
    /// long each press is held.
    fn double_jump(start_x: f32, back: f32, h1: usize, delay: usize, h2: usize) -> PathScript {
        PathScript::new([
            run_right(ticks(FACE - 16.0 - back - start_x)),
            jump(h1),
            run_right(delay),
            jump(h2),
            run_right(260),
            wait(10),
        ])
        .with_ability(Ability::DoubleJump)
    }

    fn from(room: &RoomLayout, index: usize) -> f32 {
        match arrival(room, index) {
            Arrival::At(point) => point.x,
            Arrival::Spawn => room.spawn.0,
        }
    }

    #[test]
    fn it_is_a_middle_piece_of_weight_two_with_a_low_and_a_high_port_and_no_slot() {
        let room = piece(ROOM);
        let mark = room.piece.expect("room_119 is a piece");
        assert_eq!(mark.role, PieceRole::Middle);
        assert_eq!(mark.weight, 2);
        assert!(room.slots.is_empty());
        let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
        assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
        assert!(room
            .exits
            .iter()
            .all(|e| e.locked_by.is_none() && e.door.is_none()));
        assert_ne!(room.exits[0].target_room, room.exits[1].target_room);
        // Left is the low port, on the floor; Right is the high one, level with the ledge's top.
        let (low, high) = (&room.exits[0], &room.exits[1]);
        assert_eq!(
            low.offset + low.length,
            room.floor_y,
            "the low port stands on the floor"
        );
        assert_eq!(
            high.offset + high.length,
            TOP,
            "the high port stands on the ledge"
        );
    }

    #[test]
    fn it_is_one_view_wide_one_and_a_half_tall_and_nothing_in_it_hurts() {
        let room = piece(ROOM);
        let (w, h) = (room.bounds.2, room.bounds.3);
        assert!(
            (0.9 * VIEW_WIDTH..=1.1 * VIEW_WIDTH).contains(&w),
            "{w} px wide"
        );
        assert!(
            (1.4 * VIEW_HEIGHT..=1.6 * VIEW_HEIGHT).contains(&h),
            "{h} px tall against a view of {VIEW_HEIGHT}"
        );
        assert!(room.hazards.is_empty());
    }

    #[test]
    fn the_ledge_is_above_the_plain_jump_and_below_the_double_jump_with_room_each_side() {
        let room = piece(ROOM);
        let ledges: Vec<_> = room.terrain.iter().filter(|t| t.0 == FACE).collect();
        assert_eq!(ledges.len(), 1, "one ledge, the only terrain");
        assert_eq!(room.terrain.len(), 1);
        let rise = room.floor_y - ledges[0].1;
        assert_eq!(ledges[0].1, TOP);
        // No buff adds height, so the plain jump's best is the same 163 px with every buff at max.
        let plain = reach().jump_height;
        assert!(
            rise >= plain + 40.0,
            "{rise} px against a plain jump of {plain}"
        );
        assert!(
            rise <= reach().double_jump_height - 40.0,
            "{rise} px against a double jump of {}",
            reach().double_jump_height
        );
    }

    #[test]
    fn one_gate_marks_the_climb_and_the_way_back_is_a_drop_with_no_gate() {
        let room = piece(ROOM);
        let gates = gates_of(&room);
        assert_eq!(gates.len(), 1);
        let (from, exit, needs) = &gates[0];
        assert_eq!((*exit, needs.as_slice()), (1, &[Ability::DoubleJump][..]));
        // It comes in from the Right exit of room_118, the piece that leads to the low port.
        let gap = piece(118);
        let Entrance::Arrival {
            room: source,
            exit: at,
        } = from
        else {
            panic!("a gate comes in from a neighbour's exit");
        };
        assert_eq!(*source, RoomId::Custom(118));
        assert_eq!(*at, ExitRef::of(&gap.exits[1]));
        assert_eq!(gap.exits[1].target_room, RoomId::Custom(ROOM as usize));
    }

    #[test]
    fn from_the_low_port_two_jumps_reach_the_ledge_and_the_high_port() {
        let room = piece(ROOM);
        assert_blocked_without(
            &room,
            arrival(&room, 0),
            &double_jump(from(&room, 0), 24.0, 100, 55, 80),
            Target::Exit(1),
            Ability::DoubleJump,
        );
    }

    #[test]
    fn the_second_press_has_a_window_of_70_ticks_for_full_holds_and_the_run_up_does_not_matter() {
        let room = piece(ROOM);
        for back in [0.0, 24.0, 48.0, 96.0] {
            for delay in [40, 55, 70, 90, 110] {
                for (h1, h2) in [(100, 80), (100, 140), (160, 80), (160, 140)] {
                    assert_reaches(
                        &room,
                        arrival(&room, 0),
                        &double_jump(from(&room, 0), back, h1, delay, h2),
                        Target::Exit(1),
                    );
                }
            }
        }
        // From the spawn too.
        let lead = double_jump(room.spawn.0, 24.0, 100, 55, 80);
        assert_reaches(&room, Arrival::Spawn, &lead, Target::Exit(1));
    }

    #[test]
    fn a_plain_jump_never_reaches_the_ledge_from_the_floor() {
        let room = piece(ROOM);
        for hold in [20, 60, 100, 160, 200] {
            for back in [0.0, 24.0, 48.0, 96.0] {
                let script = PathScript::new([
                    run_right(ticks(FACE - 16.0 - back - from(&room, 0))),
                    jump(hold),
                    run_right(300),
                    wait(10),
                ]);
                assert_blocked(&room, arrival(&room, 0), &script, Target::Exit(1));
            }
        }
    }

    #[test]
    fn from_the_high_port_the_way_back_is_a_drop_that_needs_nothing() {
        let room = piece(ROOM);
        let walk_off = PathScript::new([
            run_left(ticks(from(&room, 1) - FACE + 24.0)),
            run_left(450),
            wait(10),
        ]);
        assert!(walk_off.holds.abilities.is_empty());
        assert_reaches(&room, arrival(&room, 1), &walk_off, Target::Exit(0));
    }

    #[test]
    fn a_crossing_takes_the_three_floor_coins_and_most_of_the_ledge_five() {
        let room = piece(ROOM);
        assert_eq!(room.items.len(), 8);
        let on_ledge = room.items.iter().filter(|i| i.position.1 < TOP).count();
        assert_eq!(on_ledge, 5);
        assert!(room.items.iter().all(|i| i.position.0 > 200.0));
        // The floor three lie on the run-up. On the ledge a player takes every coin ahead of the
        // landing, so an early or late second press (landing near the face, or farther on) takes all
        // five or leaves the first one behind: seven or eight of the eight, never fewer.
        for delay in [40, 55, 70, 90, 110] {
            let script = double_jump(from(&room, 0), 24.0, 100, delay, 80);
            let taken = coins_taken(&room, arrival(&room, 0), &script);
            assert!(taken[..3].iter().all(|t| *t), "{taken:?}");
            assert!(taken.iter().filter(|t| **t).count() >= 7, "{taken:?}");
        }
        let early = double_jump(from(&room, 0), 24.0, 100, 40, 80);
        assert!(coins_taken(&room, arrival(&room, 0), &early)
            .iter()
            .all(|t| *t));
    }
}
