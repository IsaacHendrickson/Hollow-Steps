//! A moving platform across a gap no jump or dash covers (`tests/fixtures/mover_gap.ron`): a
//! path script waits for it, rides it and steps off on the far side.
mod support;

use hollow_steps::ability::Ability;
use hollow_steps::editor::RoomLayout;
use support::path::*;

fn room() -> RoomLayout {
    let room: RoomLayout = ron::from_str(include_str!("fixtures/mover_gap.ron")).unwrap();
    room.validate_geometry().expect("the fixture room is valid");
    room
}

/// The player at rest on the far ledge.
fn far_ledge() -> Target {
    Target::area(790.0, 370.0, 170.0, 12.0)
}

/// Wait for it to come (5.4 s), step on, stand still all the way over, step off.
fn ride() -> PathScript {
    PathScript::new([wait(660), run_right(60), wait(720), run_right(90), wait(10)])
}

#[test]
fn riding_the_platform_crosses_the_gap() {
    assert_reaches(&room(), Arrival::Spawn, &ride(), far_ledge());
}

#[test]
fn the_platform_is_what_gets_the_player_over() {
    let mut bare = room();
    bare.movers.clear();
    assert_blocked(&bare, Arrival::Spawn, &ride(), far_ledge());
    // Not even a dash at the top of a running jump.
    let leap = PathScript::new([
        run_right(36),
        jump(170),
        run_right(70),
        dash(),
        run_right(200),
        wait(60),
    ])
    .with_ability(Ability::Dash);
    assert_blocked(&bare, Arrival::Spawn, &leap, far_ledge());
}

#[test]
fn a_rider_standing_still_stays_grounded_and_keeps_their_place() {
    let replay = replay(&room(), Arrival::Spawn, &ride());
    // From aboard (tick 720) until the script moves again (tick 1440).
    let aboard = &replay.samples[721..1440];
    assert!(aboard.iter().all(|s| s.grounded && s.position.y == 376.0));
    assert!(replay.samples[1440].position.x - replay.samples[721].position.x > 530.0);
}
