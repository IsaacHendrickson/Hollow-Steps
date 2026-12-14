//! A tall shaft (`tests/fixtures/wall_shaft.ron`) that a path script climbs with Wall Jump and
//! cannot climb without it.
mod support;

use hollow_steps::ability::Ability;
use hollow_steps::editor::RoomLayout;
use hollow_steps::player::PlayerConfig;
use hollow_steps::reach::Reach;
use support::path::*;

fn shaft() -> RoomLayout {
    let room: RoomLayout = ron::from_str(include_str!("fixtures/wall_shaft.ron")).unwrap();
    room.validate_geometry().expect("the fixture room is valid");
    room
}

/// Jump up the left wall, then kick from wall to wall until the right-hand ledge is underfoot.
fn climb() -> PathScript {
    let mut steps = vec![run_left(45), jump(40), run_left(39)];
    for _ in 0..2 {
        steps.extend([wall_kick(80), run_right(79), wall_kick(80), run_left(79)]);
    }
    // The fifth kick clears the ledge: on over it to the exit.
    steps.extend([wall_kick(80), run_right(200), wait(20)]);
    PathScript::new(steps).with_ability(Ability::WallJump)
}

#[test]
fn the_shaft_is_climbed_with_the_wall_jump_and_not_without_it() {
    let room = shaft();
    assert_reaches(&room, Arrival::Spawn, &climb(), Target::Exit(0));
    assert_blocked_without(
        &room,
        Arrival::Spawn,
        &climb(),
        Target::Exit(0),
        Ability::WallJump,
    );
}

#[test]
fn no_other_jump_gets_near_the_ledge() {
    let room = shaft();
    let rise = room.floor_y - room.terrain[1].1;
    let reach = Reach::of(&PlayerConfig::default());
    assert!(rise > 2.0 * reach.double_jump_height, "{rise} {reach:?}");
}
