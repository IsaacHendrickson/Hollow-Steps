//! The Swooper's loop: sit on the perch, climb over the player, warn, dive at where the
//! player was, rest, skim home. It walks as a `Ground` enemy and stays in the air through its
//! actions, because a `Flying` enemy is held on its hover line and could not dive. Built from
//! inline definitions that mirror the shipped shape, so editing the shipped RON never breaks
//! these tests.

use std::sync::Arc;

use hollow_steps::behavior::BehaviorDefinition;
use hollow_steps::enemy::{Enemy, EnemyDefinition};
use hollow_steps::player::WorldBounds;
use hollow_steps::terrain::Terrain;
use macroquad::math::Vec2;

const BOUNDS: WorldBounds = WorldBounds::new(0.0, 1920.0, 540.0);
const DT: f32 = 1.0 / 120.0;
const PLAYER: Vec2 = Vec2::new(32.0, 48.0);
const PLAYER_Y: f32 = 540.0 - 24.0;
const SIZE: (f32, f32) = (34.0, 30.0);
const PERCH_X: f32 = 960.0;
const PERCH_Y: f32 = 540.0 - 15.0;
const WAKE: f32 = 320.0;
const GIVE_UP: f32 = 430.0;
const WARNING_SECS: f32 = 0.7;

const SWOOPER: &str = r#"(initial_state: "roost", states: [
    (name: "roost", actions: [wait(seconds: 0.3)], transitions: [
        (target: "rise", condition: player_distance_less_than(320.0))]),
    (name: "rise", actions: [jump_to_player(speed: 400.0, dx: 0.0, dy: -150.0)], transitions: [
        (target: "hover", condition: action_finished),
        (target: "home", condition: timer_elapsed(2.5))]),
    (name: "hover", actions: [hover(seconds: 0.5)], transitions: [
        (target: "home", condition: player_distance_greater_than(430.0)),
        (target: "dive", condition: action_finished)]),
    (name: "dive", actions: [
        jump_to(air_time_secs: 0.42, dx: 0.0, dy: 8.0, arc_height: 0.0, attack: None,
            recovery_secs: 0.6, telegraph_secs: 0.7)], transitions: [
        (target: "home", condition: action_finished)]),
    (name: "home", actions: [patrol(speed: 300.0)], transitions: [
        (target: "roost", condition: timer_elapsed(2.6))])])"#;

fn swooper() -> Enemy {
    let definition = EnemyDefinition {
        name: "swooper".into(),
        health: 20,
        size: SIZE,
        visual_size: None,
        contact_damage: 10,
        behavior: "swooper".into(),
        body: None,
        death_secs: 0.0,
        movement: Default::default(),
    };
    let behavior = Arc::new(BehaviorDefinition::from_ron(SWOOPER).unwrap());
    Enemy::from_definition(&definition, behavior, PERCH_X, PERCH_X, BOUNDS).unwrap()
}

fn step(enemy: &mut Enemy, player_x: f32) {
    enemy.update_with_player_size(Vec2::new(player_x, PLAYER_Y), PLAYER, DT, BOUNDS);
}

fn state(enemy: &Enemy) -> String {
    enemy.behavior().state_name().to_owned()
}

/// Steps with the player at `player_x` until the enemy enters `wanted`.
fn run_until(enemy: &mut Enemy, player_x: f32, wanted: &str) {
    for _ in 0..2_000 {
        if state(enemy) == wanted {
            return;
        }
        step(enemy, player_x);
    }
    panic!("never reached {wanted:?}, stuck in {:?}", state(enemy));
}

fn touches(enemy: &Enemy, player_x: f32) -> bool {
    enemy.touches(Vec2::new(player_x, PLAYER_Y), PLAYER)
}

#[test]
fn it_sits_on_the_floor_until_the_player_comes_within_reach() {
    let rise = PERCH_Y - PLAYER_Y;
    let reach = (WAKE * WAKE - rise * rise).sqrt();
    let mut enemy = swooper();
    for _ in 0..600 {
        step(&mut enemy, PERCH_X - reach - 1.0);
    }
    assert_eq!(state(&enemy), "roost");
    assert_eq!(enemy.position(), Vec2::new(PERCH_X, PERCH_Y));
    step(&mut enemy, PERCH_X - reach + 1.0);
    assert_eq!(state(&enemy), "rise");
}

#[test]
fn it_climbs_over_the_player_and_holds_there_to_warn() {
    let player = PERCH_X - 100.0;
    let mut enemy = swooper();
    run_until(&mut enemy, player, "hover");
    assert_eq!(enemy.position(), Vec2::new(player, PLAYER_Y - 150.0));
    run_until(&mut enemy, player, "dive");
    let held = enemy.position();
    let mut warned = 0;
    while enemy.behavior().attack_warning().is_some()
        || enemy.behavior().warning(SIZE.into()).is_some()
    {
        assert_eq!(enemy.position(), held, "the wind-up holds still");
        step(&mut enemy, player);
        warned += 1;
        assert!(warned < 200, "the warning ends");
    }
    let seconds = warned as f32 * DT;
    assert!(
        (seconds - WARNING_SECS).abs() < 0.05,
        "warned for {seconds}"
    );
}

#[test]
fn the_dive_goes_to_where_the_player_was_and_a_step_aside_avoids_it() {
    let was = PERCH_X - 100.0;
    let mut enemy = swooper();
    run_until(&mut enemy, was, "dive");
    // The warning has started: the player steps away from under it.
    step(&mut enemy, was);
    let now = was + 70.0;
    let mut lowest = enemy.position();
    while state(&enemy) == "dive" {
        step(&mut enemy, now);
        assert!(!touches(&enemy, now), "hit at {:?}", enemy.position());
        if enemy.position().y > lowest.y {
            lowest = enemy.position();
        }
    }
    assert!((lowest.x - was).abs() < 1.0, "landed at {lowest:?}");
    assert!(
        (lowest.y - (PLAYER_Y + 8.0)).abs() < 1.0,
        "landed at {lowest:?}"
    );
}

#[test]
fn a_player_who_stands_still_is_hit() {
    let player = PERCH_X - 100.0;
    let mut enemy = swooper();
    run_until(&mut enemy, player, "dive");
    let mut hit = false;
    while state(&enemy) == "dive" {
        step(&mut enemy, player);
        hit |= touches(&enemy, player);
    }
    assert!(hit);
}

#[test]
fn a_player_who_leaves_during_the_hover_is_not_dived_on() {
    let player = PERCH_X - 100.0;
    let mut enemy = swooper();
    run_until(&mut enemy, player, "hover");
    step(&mut enemy, player - GIVE_UP);
    assert_eq!(state(&enemy), "home");
    for _ in 0..1_200 {
        step(&mut enemy, 100.0);
        assert_ne!(state(&enemy), "dive");
    }
    assert_eq!(enemy.position(), Vec2::new(PERCH_X, PERCH_Y));
}

#[test]
fn a_climb_that_is_blocked_gives_up_instead_of_sticking() {
    // A slab just over the perch: the flight can never reach the point over the player.
    let slab = Terrain::from_tuples(&[(0.0, PERCH_Y - 60.0, 1920.0, 16.0)]);
    let mut enemy = swooper();
    let player = Vec2::new(PERCH_X - 100.0, PLAYER_Y);
    let mut states = Vec::new();
    for _ in 0..600 {
        enemy.update_with_terrain(player, PLAYER, DT, BOUNDS, &slab);
        if states.last() != Some(&state(&enemy)) {
            states.push(state(&enemy));
        }
    }
    assert_eq!(states[..2], ["rise", "home"], "{states:?}");
}

#[test]
fn every_climb_starts_from_the_perch_however_the_player_leads_it() {
    // While it sits the player comes near; once it is up the player only ever moves further on,
    // keeping just inside the range that lets it dive.
    let mut player = PERCH_X + 200.0;
    let mut enemy = swooper();
    let mut climbs = 0;
    let mut furthest = PERCH_X;
    for _ in 0..12_000 {
        let before = state(&enemy);
        let from = enemy.position();
        player = if before == "roost" {
            PERCH_X + 200.0
        } else {
            player
                .max(from.x + GIVE_UP - 160.0)
                .min(BOUNDS.right - 16.0)
        };
        step(&mut enemy, player);
        if before == "roost" && state(&enemy) == "rise" {
            climbs += 1;
            assert_eq!(from, Vec2::new(PERCH_X, PERCH_Y));
        }
        furthest = furthest.max(enemy.position().x);
    }
    assert!(climbs >= 3, "{climbs} climbs");
    assert!(furthest <= PERCH_X + WAKE + GIVE_UP, "{furthest}");
}
