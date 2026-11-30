//! Path scripts for the start pool of dungeon pieces (`assets/rooms/room_109.ron` and on): each
//! script is played on the real `Player` by `tests/support/path.rs` on the shipped room, from the
//! spawn or from the arrival of a port, to every other port and every slot. Unlike the other
//! shipped-content checks these name coordinates: a path needs them, and they are the room's own
//! numbers read back from its file.
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::editor_files::read_document;
use hollow_steps::exit_arrival::arrival_next_to;

use crate::support::path::*;

/// The layout of `assets/rooms/room_<number>.ron`.
fn piece(number: u32) -> RoomLayout {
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
fn arrival(room: &RoomLayout, index: usize) -> Arrival {
    Arrival::At(arrival_next_to(room, index).expect("an arrival next to the exit"))
}

/// Ticks of walking that cover `px` at the shipped move speed.
fn ticks(px: f32) -> usize {
    use hollow_steps::player::PlayerConfig;
    use hollow_steps::timestep::FIXED_STEP_SECONDS;
    (px.abs() / (PlayerConfig::default().move_speed * FIXED_STEP_SECONDS)).round() as usize
}

/// A box a player's center must end in: `x`, `y` is the top left, in room coordinates.
fn stand(x: f32, y: f32, w: f32, h: f32) -> Target {
    Target::area(x, y, w, h)
}

mod first_steps {
    use super::*;

    const ROOM: u32 = 109;

    /// Spawn, a walk to the pit's edge, a jump, a walk to the right port.
    fn walk_and_jump() -> PathScript {
        PathScript::new([run_right(120), jump(110), run_right(340), wait(30)])
    }

    /// The same from the right port back to the spawn ground, going left.
    fn walk_back_and_jump() -> PathScript {
        PathScript::new([run_left(170), jump(110), run_left(340), wait(30)])
    }

    #[test]
    fn from_the_spawn_the_pit_is_jumped_to_the_right_port() {
        let room = piece(ROOM);
        assert_reaches(&room, Arrival::Spawn, &walk_and_jump(), Target::Exit(0));
    }

    #[test]
    fn the_jump_has_a_window_of_timing_not_a_single_tick() {
        // A teach room forgives: the jump may start 20 ticks early or at the edge and still land.
        let room = piece(ROOM);
        for walk in 100..=132 {
            let script = PathScript::new([run_right(walk), jump(110), run_right(360), wait(30)]);
            if let Err(trace) = check_reaches(&room, Arrival::Spawn, &script, Target::Exit(0)) {
                panic!("a walk of {walk} ticks before the jump does not cross:\n{trace}");
            }
        }
    }

    #[test]
    fn from_the_right_port_the_pit_is_jumped_back_to_the_spawn_ground() {
        let room = piece(ROOM);
        let spawn_ground = stand(0.0, 392.0, 360.0, 48.0);
        assert_reaches(
            &room,
            arrival(&room, 0),
            &walk_back_and_jump(),
            spawn_ground,
        );
    }

    #[test]
    fn walking_on_without_a_jump_ends_in_the_pit_and_is_not_a_way_across() {
        let room = piece(ROOM);
        let script = PathScript::new([run_right(400), wait(30)]);
        assert_blocked(&room, Arrival::Spawn, &script, Target::Exit(0));
    }

    #[test]
    fn walking_off_the_edge_lands_on_the_pit_floor_unhurt() {
        // The floor under the gap: a body that walked off stands 100 px lower, inside the pit.
        let room = piece(ROOM);
        let script = PathScript::new([run_right(160), wait(90)]);
        assert_reaches(
            &room,
            Arrival::Spawn,
            &script,
            stand(360.0, 492.0, 200.0, 48.0),
        );
    }

    #[test]
    fn a_miss_costs_a_climb_out_on_the_far_side() {
        // Walk off the edge, fall 100 px, walk to the east wall, jump out and go on to the port.
        let room = piece(ROOM);
        let script = PathScript::new([run_right(250), jump(110), run_right(380), wait(30)]);
        assert_reaches(&room, Arrival::Spawn, &script, Target::Exit(0));
    }

    #[test]
    fn a_miss_costs_a_climb_out_on_the_near_side() {
        // Walk off the edge, fall, turn back to the west wall, jump out onto the spawn ground.
        let room = piece(ROOM);
        let script = PathScript::new([
            run_right(150),
            run_left(120),
            jump(110),
            run_left(80),
            wait(30),
        ]);
        assert_reaches(
            &room,
            Arrival::Spawn,
            &script,
            stand(0.0, 392.0, 360.0, 48.0),
        );
    }
}

mod first_spikes {
    use super::*;
    use macroquad::math::Vec2;

    const ROOM: u32 = 110;
    /// The step-up jump leaves the floor this far from the middle of the room's near ledge face.
    const STEP_UP_AT: f32 = 254.0;
    const ROOM_WIDTH: f32 = 1440.0;

    /// Hop up the near pad, walk `along` ticks to its edge, jump the trench, walk off the far pad
    /// and on to the port. Going left is the same script mirrored.
    fn crossing(rightwards: bool, first_walk: usize, along: usize) -> PathScript {
        let run = |ticks| {
            if rightwards {
                run_right(ticks)
            } else {
                run_left(ticks)
            }
        };
        PathScript::new([
            run(first_walk),
            jump(100),
            run(along),
            jump(110),
            run(420),
            wait(30),
        ])
    }

    /// Ticks of walking from the arrival of port `index` to the place the step-up jump starts.
    fn first_walk(room: &RoomLayout, port: usize) -> usize {
        let at = arrival_next_to(room, port).expect("an arrival").x;
        let start = if port == 0 {
            STEP_UP_AT
        } else {
            ROOM_WIDTH - STEP_UP_AT
        };
        ticks((start - at).abs())
    }

    #[test]
    fn from_the_spawn_over_the_pad_and_the_trench_to_the_right_port() {
        let room = piece(ROOM);
        let script = crossing(true, ticks(STEP_UP_AT - room.spawn.0), 218);
        assert_reaches(&room, Arrival::Spawn, &script, Target::Exit(1));
    }

    #[test]
    fn from_the_left_port_the_way_over_the_spikes_leads_to_the_right_port() {
        let room = piece(ROOM);
        let script = crossing(true, first_walk(&room, 0), 218);
        assert_reaches(&room, arrival(&room, 0), &script, Target::Exit(1));
    }

    #[test]
    fn from_the_right_port_the_way_over_the_spikes_leads_to_the_left_port() {
        let room = piece(ROOM);
        let script = crossing(false, first_walk(&room, 1), 218);
        assert_reaches(&room, arrival(&room, 1), &script, Target::Exit(0));
    }

    #[test]
    fn the_spawn_is_a_walk_from_the_left_port() {
        let room = piece(ROOM);
        let script = PathScript::new([run_left(120), wait(10)]);
        assert_reaches(&room, Arrival::Spawn, &script, Target::Exit(0));
    }

    #[test]
    fn the_jump_over_the_trench_has_a_window_from_both_sides() {
        // A test room forgives a little: the takeoff may fall anywhere in a window of 23 ticks
        // (about 42 px of walking along the pad) and the player still lands on the far pad.
        let room = piece(ROOM);
        for along in 214..=236 {
            let right = crossing(true, ticks(STEP_UP_AT - room.spawn.0), along);
            if let Err(trace) = check_reaches(&room, Arrival::Spawn, &right, Target::Exit(1)) {
                panic!("rightwards, {along} ticks along the pad:\n{trace}");
            }
            let left = crossing(false, first_walk(&room, 1), along);
            if let Err(trace) = check_reaches(&room, arrival(&room, 1), &left, Target::Exit(0)) {
                panic!("leftwards, {along} ticks along the pad:\n{trace}");
            }
        }
    }

    #[test]
    fn each_pad_is_a_ledge_to_stop_on_and_read_the_spikes_from() {
        let room = piece(ROOM);
        let from_left = PathScript::new([
            run_right(ticks(STEP_UP_AT - room.spawn.0)),
            jump(100),
            run_right(218),
            wait(60),
        ]);
        assert_reaches(
            &room,
            Arrival::Spawn,
            &from_left,
            stand(560.0, 412.0, 80.0, 48.0),
        );
        let from_right = PathScript::new([
            run_left(first_walk(&room, 1)),
            jump(100),
            run_left(218),
            wait(60),
        ]);
        assert_reaches(
            &room,
            arrival(&room, 1),
            &from_right,
            stand(800.0, 412.0, 80.0, 48.0),
        );
    }

    #[test]
    fn walking_off_the_pad_without_a_jump_meets_the_spikes() {
        let room = piece(ROOM);
        let script = PathScript::new([
            run_right(ticks(STEP_UP_AT - room.spawn.0)),
            jump(100),
            run_right(400),
        ]);
        assert_blocked(&room, Arrival::Spawn, &script, Target::Exit(1));
        let trace = check_reaches(&room, Arrival::Spawn, &script, Target::Exit(1))
            .expect_err("the walk must not reach the port");
        assert!(
            trace.contains("hit hazard"),
            "the spikes end the walk:\n{trace}"
        );
    }

    #[test]
    fn a_jump_started_too_early_lands_unhurt_in_the_pocket_beside_the_spikes() {
        let room = piece(ROOM);
        let script = PathScript::new([
            run_right(ticks(STEP_UP_AT - room.spawn.0)),
            jump(100),
            run_right(150),
            jump(110),
            run_right(200),
            wait(30),
        ]);
        let east_pocket = stand(760.0, 492.0, 40.0, 48.0);
        assert_reaches(&room, Arrival::Spawn, &script, east_pocket);
    }

    #[test]
    fn with_the_spikes_taken_away_every_spot_of_the_trench_has_a_way_up() {
        // The replay stops at the first touch of a hazard, so a body thrown up by a hit cannot
        // be played. This proves the geometry alone: from the middle of the trench, jump toward
        // either pad and stand on it.
        let mut room = piece(ROOM);
        room.hazards.clear();
        let middle = Arrival::At(Vec2::new(720.0, 516.0));
        let west = PathScript::new([run_left(5), jump(100), run_left(80), wait(120)]);
        assert_reaches(&room, middle, &west, stand(288.0, 412.0, 352.0, 48.0));
        let east = PathScript::new([run_right(5), jump(100), run_right(80), wait(120)]);
        assert_reaches(&room, middle, &east, stand(800.0, 412.0, 352.0, 48.0));
    }

    #[test]
    fn from_either_pocket_the_climb_out_leads_to_the_near_pad() {
        let room = piece(ROOM);
        // The pockets are the 40 px of bare floor between a pad's face and the spikes.
        let west = Arrival::At(Vec2::new(660.0, 516.0));
        let up_west = PathScript::new([jump(100), run_left(70), wait(120)]);
        assert_reaches(&room, west, &up_west, stand(288.0, 412.0, 352.0, 48.0));
        let east = Arrival::At(Vec2::new(780.0, 516.0));
        let up_east = PathScript::new([jump(100), run_right(70), wait(120)]);
        assert_reaches(&room, east, &up_east, stand(800.0, 412.0, 352.0, 48.0));
    }
}
