//! The wall slide and kick (`wall_jump.rs`): when they happen and what must never happen. Every
//! number comes from a config written here, not the shipped one.
use super::*;

const BOUNDS: WorldBounds = WorldBounds::new(0.0, 960.0, 460.0);
const DT: f32 = 1.0 / 120.0;
const SLIDE: f32 = 100.0;
const KICK_X: f32 = 250.0;
const KICK_Y: f32 = 400.0;
/// 18 ticks.
const LOCK: f32 = 0.15;
/// The left face of the tall wall of `wall()`, and where a body flush against it stands.
const FACE: f32 = 500.0;
const FLUSH: f32 = FACE - 16.0;

fn config() -> PlayerConfig {
    PlayerConfig {
        wall_slide_speed: SLIDE,
        wall_jump_speed_x: KICK_X,
        wall_jump_speed_y: KICK_Y,
        wall_jump_lock_seconds: LOCK,
        ..PlayerConfig::default()
    }
}

fn wall() -> Terrain {
    Terrain::from_tuples(&[(FACE, 0.0, 40.0, 460.0)])
}

/// Two walls 120 px apart: faces at x 380 and 500.
fn shaft() -> Terrain {
    Terrain::from_tuples(&[(340.0, 0.0, 40.0, 420.0), (FACE, 0.0, 40.0, 460.0)])
}

fn keys(move_axis: f32) -> PlayerInput {
    PlayerInput {
        move_axis,
        ..PlayerInput::default()
    }
}

fn press(move_axis: f32) -> PlayerInput {
    PlayerInput {
        jump_pressed: true,
        ..keys(move_axis)
    }
}

/// A player in the air at `(x, y)` holding `items`.
fn airborne_with(items: &[Item], x: f32, y: f32) -> Player {
    let mut player = Player::new(Vec2::ZERO, config());
    for item in items {
        player.collect_item(*item);
    }
    player.place_at(Vec2::new(x, y), BOUNDS);
    player
}

fn airborne(x: f32, y: f32) -> Player {
    airborne_with(&[Item::WallJump], x, y)
}

fn step(player: &mut Player, terrain: &Terrain, input: PlayerInput) {
    player.update_with_terrain(input, DT, BOUNDS, terrain);
}

fn run(player: &mut Player, terrain: &Terrain, input: PlayerInput, ticks: usize) {
    for _ in 0..ticks {
        step(player, terrain, input);
    }
}

fn jumps(player: &mut Player) -> usize {
    player
        .take_events()
        .iter()
        .filter(|event| **event == GameEvent::PlayerJumped)
        .count()
}

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 1e-2,
        "{actual} is not {expected}"
    );
}

/// The upward speed right after a tick with a launch of `speed`: gravity acts in the same tick.
fn after_launch(speed: f32) -> f32 {
    -speed + config().gravity * DT
}

#[test]
fn holding_toward_a_wall_caps_the_fall_and_letting_go_or_holding_away_does_not() {
    let mut player = airborne(FLUSH, 100.0);
    run(&mut player, &wall(), keys(1.0), 30);
    near(player.velocity().y, SLIDE);
    near(player.position().x, FLUSH);

    for axis in [0.0, -1.0] {
        let mut other = airborne(FLUSH, 100.0);
        run(&mut other, &wall(), keys(axis), 30);
        assert!(other.velocity().y > SLIDE * 3.0, "{axis}: {:?}", other);
    }
}

#[test]
fn a_fast_fall_is_slowed_the_moment_the_player_holds_toward_the_wall() {
    let mut player = airborne(FLUSH, 100.0);
    run(&mut player, &wall(), keys(0.0), 40);
    assert!(player.velocity().y > SLIDE * 3.0);
    step(&mut player, &wall(), keys(1.0));
    near(player.velocity().y, SLIDE);
}

#[test]
fn a_press_beside_a_wall_kicks_up_and_away_once() {
    for axis in [1.0, 0.0, -1.0] {
        let mut player = airborne(FLUSH, 200.0);
        player.take_events();

        step(&mut player, &wall(), press(axis));

        near(player.velocity().y, after_launch(KICK_Y));
        near(player.velocity().x, -KICK_X);
        assert_eq!(player.facing(), -1.0, "{axis}");
        assert!(player.position().x < FLUSH);
        assert_eq!(jumps(&mut player), 1, "{axis}");
    }
}

#[test]
fn a_kick_off_a_wall_on_the_left_goes_right() {
    let terrain = shaft();
    let mut player = airborne(380.0 + 16.0, 200.0);
    step(&mut player, &terrain, press(-1.0));
    near(player.velocity().x, KICK_X);
    assert_eq!(player.facing(), 1.0);
}

#[test]
fn the_rooms_side_edges_are_walls_too() {
    let mut player = airborne(16.0, 100.0);
    for _ in 0..30 {
        player.update(keys(-1.0), DT, BOUNDS);
    }
    near(player.velocity().y, SLIDE);
    player.update(press(-1.0), DT, BOUNDS);
    near(player.velocity().x, KICK_X);
    near(player.velocity().y, after_launch(KICK_Y));
}

#[test]
fn a_chain_of_kicks_climbs_a_shaft_of_two_walls() {
    let terrain = shaft();
    let mut player = Player::new(Vec2::ZERO, config());
    player.collect_item(Item::WallJump);
    player.place_on_floor(440.0, BOUNDS);
    let start = player.position().y;
    step(&mut player, &terrain, press(1.0));
    player.take_events();

    let (mut heading, mut kicks, mut highest) = (1.0, 0, start);
    for _ in 0..900 {
        let x = player.position().x;
        let at_wall = if heading > 0.0 {
            x >= FLUSH - 0.01
        } else {
            x <= 396.0 + 0.01
        };
        let input = PlayerInput {
            move_axis: heading,
            jump_pressed: at_wall && !player.is_grounded(),
            jump_held: true,
            ..PlayerInput::default()
        };
        step(&mut player, &terrain, input);
        if jumps(&mut player) > 0 {
            kicks += 1;
            heading = -heading;
        }
        highest = highest.min(player.position().y);
    }
    assert!(kicks >= 5, "kicks: {kicks}");
    assert!(start - highest > 300.0, "climbed {}", start - highest);
}

#[test]
fn the_held_direction_is_ignored_until_the_lock_ends() {
    let mut player = airborne(FLUSH, 200.0);
    step(&mut player, &wall(), press(1.0));
    // The press tick is the first of the 18 locked ones; the 18th ends the lock.
    for tick in 2..18 {
        step(&mut player, &wall(), keys(1.0));
        near(player.velocity().x, -KICK_X);
        assert_eq!(player.facing(), -1.0, "tick {tick}");
    }
    near(player.position().x, FLUSH - 17.0 * DT * KICK_X);
    step(&mut player, &wall(), keys(1.0));
    step(&mut player, &wall(), keys(1.0));
    near(player.velocity().x, config().move_speed);
    assert_eq!(player.facing(), 1.0);
}

#[test]
fn with_nothing_held_the_kick_carries_for_the_lock_and_no_longer() {
    let mut player = airborne(FLUSH, 200.0);
    step(&mut player, &wall(), press(0.0));
    run(&mut player, &wall(), keys(0.0), 30);
    near(player.position().x, FLUSH - LOCK * KICK_X);
    assert_eq!(player.velocity().x, 0.0);
}

#[test]
fn a_press_just_before_reaching_the_wall_kicks_from_the_buffer() {
    let mut player = airborne(FLUSH - 10.0, 200.0);
    player.take_events();
    step(&mut player, &wall(), press(1.0));
    assert_eq!(jumps(&mut player), 0, "not touching yet");
    run(&mut player, &wall(), keys(1.0), 8);
    assert_eq!(jumps(&mut player), 1);
    assert!(player.velocity().x < 0.0 && player.velocity().y < 0.0);
}

#[test]
fn a_press_too_long_before_reaching_the_wall_is_forgotten() {
    let mut player = airborne(FLUSH - 60.0, 100.0);
    player.take_events();
    step(&mut player, &wall(), press(1.0));
    run(&mut player, &wall(), keys(1.0), 60);
    assert_eq!(jumps(&mut player), 0);
    near(player.velocity().y, SLIDE);
}

#[test]
fn without_the_ability_there_is_no_slide_and_no_kick() {
    let mut player = airborne_with(&[Item::DoubleJump, Item::Dash], FLUSH, 100.0);
    player.air_jump_used = true;
    run(&mut player, &wall(), keys(1.0), 30);
    assert!(player.velocity().y > SLIDE * 3.0);
    player.take_events();
    let before = player.velocity().y;
    step(&mut player, &wall(), press(1.0));
    near(player.velocity().y, before + config().gravity * DT);
    assert_eq!(jumps(&mut player), 0);
}

#[test]
fn on_the_ground_beside_a_wall_a_press_is_the_ordinary_jump() {
    let mut player = airborne(FLUSH, 436.0);
    step(&mut player, &wall(), keys(1.0));
    assert!(player.is_grounded(), "no slide on the floor");
    player.take_events();

    step(&mut player, &wall(), press(1.0));

    near(player.velocity().y, after_launch(config().jump_speed));
    near(player.position().x, FLUSH);
    assert_eq!(jumps(&mut player), 1);
}

#[test]
fn a_coyote_jump_wins_over_a_kick() {
    // A ledge ending at x 300 and a wall whose face the body touches just past it.
    let terrain = Terrain::from_tuples(&[(100.0, 400.0, 200.0, 20.0), (333.0, 0.0, 40.0, 460.0)]);
    let mut player = airborne(280.0, 376.0);
    step(&mut player, &terrain, keys(0.0));
    for _ in 0..60 {
        if !player.is_grounded() {
            break;
        }
        step(&mut player, &terrain, keys(1.0));
    }
    assert!(!player.is_grounded() && player.coyote_remaining > 0.0);

    step(&mut player, &terrain, press(1.0));

    near(player.velocity().y, after_launch(config().jump_speed));
    assert_eq!(player.wall_lock_remaining, 0.0);
}

#[test]
fn a_wall_one_pixel_away_is_not_touched() {
    let mut player = airborne(FLUSH - 1.0, 100.0);
    player.take_events();
    let before = player.velocity().y;
    step(&mut player, &wall(), press(0.0));
    near(player.velocity().y, before + config().gravity * DT);
    assert_eq!(jumps(&mut player), 0);
}

#[test]
fn a_ceiling_is_not_a_wall() {
    let ceiling = Terrain::from_tuples(&[(100.0, 340.0, 400.0, 20.0)]);
    for axis in [1.0, 0.0, -1.0] {
        let mut player = airborne(300.0, 360.0 + 24.0);
        player.take_events();
        step(&mut player, &ceiling, press(axis));
        near(player.velocity().y, config().gravity * DT);
        assert_eq!(jumps(&mut player), 0, "{axis}");
    }
}

#[test]
fn nothing_kicks_or_slides_during_a_dash() {
    let mut player = airborne_with(&[Item::WallJump, Item::Dash], FLUSH, 200.0);
    player.dash_remaining = 0.1;
    player.facing = 1.0;
    player.take_events();
    step(&mut player, &wall(), press(1.0));
    assert_eq!(jumps(&mut player), 0);
    assert_eq!(player.velocity().y, 0.0);
    // The wall ended the dash; the press still waits in the buffer, as for the other jumps.
    step(&mut player, &wall(), keys(1.0));
    assert_eq!(jumps(&mut player), 1);
}

#[test]
fn a_dash_after_a_kick_goes_away_from_the_wall_and_ends_the_lock() {
    let mut player = airborne_with(&[Item::WallJump, Item::Dash], FLUSH, 200.0);
    step(&mut player, &wall(), press(1.0));
    step(
        &mut player,
        &wall(),
        PlayerInput {
            dash_pressed: true,
            ..keys(1.0)
        },
    );
    assert_eq!(player.velocity().x, -config().dash_speed);
    assert_eq!(player.wall_lock_remaining, 0.0);
}

#[test]
fn a_kick_refills_neither_the_air_jump_nor_the_air_dash() {
    let mut player = airborne_with(
        &[Item::WallJump, Item::DoubleJump, Item::Dash],
        FLUSH,
        200.0,
    );
    player.air_jump_used = true;
    player.air_dash_used = true;
    step(&mut player, &wall(), press(1.0));
    near(player.velocity().y, after_launch(KICK_Y));
    assert!(player.air_jump_used && player.air_dash_used);
}

#[test]
fn beside_a_wall_the_press_is_a_kick_and_the_air_jump_is_kept() {
    let mut player = airborne_with(&[Item::WallJump, Item::DoubleJump], FLUSH, 200.0);
    step(&mut player, &wall(), press(1.0));
    near(player.velocity().y, after_launch(KICK_Y));
    assert!(!player.air_jump_used);
}

#[test]
fn between_two_touching_walls_the_faced_one_is_kicked_off() {
    let slot = Terrain::from_tuples(&[(428.0, 0.0, 40.0, 420.0), (FACE, 0.0, 40.0, 420.0)]);
    for facing in [1.0, -1.0] {
        let mut player = airborne(FLUSH, 200.0);
        player.facing = facing;
        step(&mut player, &slot, press(0.0));
        assert_eq!(player.facing(), -facing);
    }
}

#[test]
fn landing_and_placing_end_the_lock() {
    let mut player = Player::new(
        Vec2::ZERO,
        PlayerConfig {
            wall_jump_lock_seconds: 5.0,
            wall_jump_speed_x: 20.0,
            ..config()
        },
    );
    player.collect_item(Item::WallJump);
    player.place_at(Vec2::new(FLUSH, 400.0), BOUNDS);
    step(&mut player, &wall(), press(0.0));
    for _ in 0..300 {
        step(&mut player, &wall(), keys(0.0));
    }
    assert!(player.is_grounded());
    step(&mut player, &wall(), keys(-1.0));
    near(player.velocity().x, -config().move_speed);

    player.place_at(Vec2::new(FLUSH, 200.0), BOUNDS);
    step(&mut player, &wall(), press(0.0));
    assert!(player.wall_lock_remaining > 0.0);
    player.place_at(Vec2::new(300.0, 200.0), BOUNDS);
    assert_eq!(player.wall_lock_remaining, 0.0);
}

#[test]
fn a_zero_step_kicks_without_moving_or_using_up_the_lock() {
    let mut player = airborne(FLUSH, 200.0);
    player.update_with_terrain(press(1.0), 0.0, BOUNDS, &wall());
    assert_eq!(player.velocity(), Vec2::new(-KICK_X, -KICK_Y));
    assert_eq!(player.position(), Vec2::new(FLUSH, 200.0));
    assert_eq!(player.wall_lock_remaining, LOCK);
}

#[test]
fn a_very_long_step_keeps_the_kick_speed_only_for_the_lock() {
    let mut player = airborne(FLUSH, 200.0);
    player.update_with_terrain(press(0.0), 0.5, BOUNDS, &wall());
    near(player.position().x, FLUSH - KICK_X * LOCK);
    assert_eq!(player.wall_lock_remaining, 0.0);
    assert_eq!(player.velocity().x, 0.0);

    // A very long step while sliding still falls no faster than the slide speed.
    let mut sliding = airborne(FLUSH, 100.0);
    sliding.update_with_terrain(keys(1.0), 2.0, BOUNDS, &wall());
    assert!(sliding.velocity().y <= SLIDE);
    assert!(sliding.position().y <= 100.0 + SLIDE * 2.0 + 0.01);
}

#[test]
fn the_pickup_grants_the_wall_jump_and_a_run_ending_takes_it_away() {
    let mut player = airborne(FLUSH, 200.0);
    assert!(player.abilities().has(Ability::WallJump));
    player.reset_for_run();
    assert!(!player.abilities().has(Ability::WallJump));
    player.place_at(Vec2::new(FLUSH, 200.0), BOUNDS);
    step(&mut player, &wall(), press(1.0));
    assert_eq!(jumps(&mut player), 0, "no kick in the next run");
}
