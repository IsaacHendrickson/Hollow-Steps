//! A row of crumbling platforms over a pit (`tests/fixtures/crumble_row.ron`): a path script runs
//! across it, one that stops on it falls, and the pit has its own way out.
mod support;

use hollow_steps::editor::RoomLayout;
use support::path::*;

fn room() -> RoomLayout {
    let room: RoomLayout = ron::from_str(include_str!("fixtures/crumble_row.ron")).unwrap();
    room.validate_geometry().expect("the fixture room is valid");
    room
}

/// The player at rest on the far ledge.
fn far_ledge() -> Target {
    Target::area(660.0, 370.0, 260.0, 12.0)
}

/// Hop the opening, then do not stop.
fn cross() -> PathScript {
    PathScript::new([run_right(45), jump(1), run_right(300), wait(10)])
}

/// The same hop, then stand still on the row.
fn dawdle() -> PathScript {
    PathScript::new([run_right(45), jump(1), run_right(100), wait(180)])
}

#[test]
fn running_across_the_row_reaches_the_far_ledge() {
    assert_reaches(&room(), Arrival::Spawn, &cross(), far_ledge());
}

#[test]
fn the_row_is_what_carries_the_player() {
    let mut bare = room();
    bare.crumbles.clear();
    let replay = replay(&bare, Arrival::Spawn, &cross());
    assert!(replay.last().position.x < 624.0, "{:?}", replay.last());
}

#[test]
fn standing_still_on_the_row_drops_the_player_into_the_pit() {
    let replay = replay(&room(), Arrival::Spawn, &dawdle());
    let stood = replay
        .samples
        .iter()
        .any(|s| s.grounded && s.position.x > 240.0 && s.position.y == 376.0);
    assert!(stood, "they were on the row first");
    let last = replay.last();
    assert!(last.grounded);
    assert_eq!(last.position.y, 476.0, "on the pit floor");
}

#[test]
fn the_pit_is_a_drop_and_not_a_trap() {
    // Fall as above, run to the face of the near ledge, then up through the opening.
    let climb_out = PathScript::new([
        run_right(45),
        jump(1),
        run_right(100),
        wait(180),
        run_left(120),
        jump(60),
        run_left(70),
        wait(90),
    ]);
    assert_reaches(
        &room(),
        Arrival::Spawn,
        &climb_out,
        Target::area(20.0, 370.0, 180.0, 12.0),
    );
}
