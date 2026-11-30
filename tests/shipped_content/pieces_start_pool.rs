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
