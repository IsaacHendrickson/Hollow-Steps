//! The wall kick's numbers, checked by playing them on the real `Player`: a chain of kicks climbs
//! a shaft a little narrower than the distance and sinks in one a little wider, and a jump beside
//! a wall with one kick at its top rises as high as the interval says.
use super::*;
use crate::terrain::Terrain;

/// The left face of the right-hand wall of the fixtures.
const RIGHT: f32 = 500.0;
const DT: f32 = FIXED_STEP_SECONDS;

fn bounds() -> WorldBounds {
    WorldBounds::new(-2_000.0, 2_000.0, 3_000.0).with_top(-20_000.0)
}

/// Kicks from wall to wall of a shaft `width` px wide, high above its floor: a jump press on the
/// tick after a wall is touched, jump held all along, steering for the wall ahead. The height (y,
/// downward) the body was at for each of `kicks` kicks; fewer when it came down instead.
fn kick_heights(config: PlayerConfig, width: f32, kicks: usize) -> Vec<f32> {
    let left = RIGHT - width;
    let terrain = Terrain::from_tuples(&[
        (left - 40.0, -20_000.0, 40.0, 23_000.0),
        (RIGHT, -20_000.0, 40.0, 23_000.0),
    ]);
    let half = config.size.x / 2.0;
    let mut player = Player::new(Vec2::ZERO, config);
    player.collect_item(Item::WallJump);
    player.place_at(Vec2::new(left + half, 0.0), bounds());
    let (mut heading, mut press) = (1.0, true);
    let mut found = Vec::new();
    for _ in 0..1_200 {
        let before = player.position().y;
        let input = PlayerInput {
            move_axis: heading,
            jump_pressed: press,
            jump_held: true,
            ..PlayerInput::default()
        };
        player.update_with_terrain(input, DT, bounds(), &terrain);
        player.take_events();
        if press {
            found.push(before);
        }
        let ahead = if heading > 0.0 { RIGHT } else { left };
        press = (player.position().x + heading * half - ahead).abs() < 0.5;
        if press {
            heading = -heading;
        }
        if found.len() == kicks || player.is_grounded() {
            break;
        }
    }
    found
}

#[test]
fn a_chain_of_kicks_climbs_a_shaft_up_to_the_kicks_distance_and_no_wider() {
    let config = fixture();
    let distance = Reach::of(&config).wall_kick_distance;
    assert!(distance > 3.0 * config.size.x, "{distance}");

    for width in [config.size.x + 8.0, distance / 2.0, distance - 2.0] {
        let heights = kick_heights(config, width, 6);
        assert_eq!(heights.len(), 6, "{width}: {heights:?}");
        assert!(
            heights.windows(2).all(|pair| pair[1] < pair[0]),
            "every kick starts higher in a shaft {width} wide: {heights:?}"
        );
    }
    let heights = kick_heights(config, distance + 4.0, 6);
    assert!(heights.len() >= 2, "{heights:?}");
    assert!(
        heights.windows(2).all(|pair| pair[1] > pair[0]),
        "every kick starts lower: {heights:?}"
    );
}

#[test]
fn a_jump_beside_a_wall_and_a_kick_at_its_top_rises_as_high_as_the_interval_says() {
    let config = fixture();
    let interval = Interval::from_configs(&config, &config);
    let claimed = interval.height(Ability::WallJump).high;
    let terrain = Terrain::from_tuples(&[(RIGHT, -20_000.0, 40.0, 23_000.0)]);
    let mut player = Player::new(Vec2::ZERO, config);
    player.collect_item(Item::WallJump);
    player.place_at(
        Vec2::new(RIGHT - config.size.x / 2.0, 3_000.0 - config.size.y / 2.0),
        bounds(),
    );
    player.update_with_terrain(PlayerInput::default(), DT, bounds(), &terrain);
    let floor = player.position().y;
    let mut highest = floor;
    let mut kicked = false;
    for tick in 0..600 {
        let press = tick == 0 || (!kicked && player.velocity().y >= 0.0);
        kicked |= press && tick > 0;
        let input = PlayerInput {
            move_axis: if kicked { -1.0 } else { 1.0 },
            jump_pressed: press,
            jump_held: true,
            ..PlayerInput::default()
        };
        player.update_with_terrain(input, DT, bounds(), &terrain);
        player.take_events();
        highest = highest.min(player.position().y);
    }
    let rise = floor - highest;
    assert!(
        (rise - claimed).abs() < 6.0,
        "rose {rise}, claimed {claimed}"
    );
}

#[test]
fn a_stronger_kick_rises_higher_and_carries_farther_and_a_plain_jump_is_untouched() {
    let plain = Reach::of(&fixture());
    let strong = Reach::of(&PlayerConfig {
        wall_jump_speed_y: fixture().wall_jump_speed_y * 1.25,
        ..fixture()
    });
    assert!(strong.wall_kick_height > plain.wall_kick_height);
    assert!(strong.wall_kick_distance > plain.wall_kick_distance);
    assert_eq!(strong.jump_height, plain.jump_height);
    assert_eq!(strong.double_jump_distance, plain.double_jump_distance);
}

#[test]
fn a_wall_jump_that_lifts_no_higher_leaves_no_ledge_and_promises_no_gap_either_way() {
    let mut reach = Reach::of(&fixture());
    reach.wall_kick_height = 0.0;
    reach.wall_kick_distance = 0.0;
    let interval = Interval {
        without: reach,
        with: reach,
    };
    let problems = interval.problems(Ability::WallJump);
    assert_eq!(problems.len(), 1, "no gap message: {problems:?}");
    assert!(problems[0].contains("no ledge can need Wall Jump"));
}
