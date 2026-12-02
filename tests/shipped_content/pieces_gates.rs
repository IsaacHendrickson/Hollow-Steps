//! Path scripts for the gate pieces of the dungeon pool (`assets/rooms/room_118.ron` and on): each
//! piece asks the player for one thing, and each script is played on the real `Player` by
//! `tests/support/path.rs` on the shipped room. A gate is only a mark, so what these prove is the
//! mark: the script that crosses holding the ability, and the same script failing without it.
//! Like the corridor pieces' scripts they name coordinates, which are the room's own numbers read
//! back from its file.
use hollow_steps::ability::Ability;
use hollow_steps::editor::RoomLayout;
use hollow_steps::game::VIEW_WIDTH;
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
fn coins_taken(room: &RoomLayout, from: Arrival, script: &PathScript) -> Vec<bool> {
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
fn gates_of(room: &RoomLayout) -> Vec<(Entrance, usize, Vec<Ability>)> {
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
