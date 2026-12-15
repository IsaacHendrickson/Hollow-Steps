//! The Spitter's loop: stand still, wind up, spit one slow shot along a level line toward where
//! the player was, rest, and do it again. The perched one is the same creature held still on a
//! ledge (a `Flying` enemy with no bob, as a room placement has no height) with its own, slower
//! rhythm. Built from inline definitions that mirror the shipped shape, so editing the shipped
//! RON never breaks these tests.

use std::sync::Arc;

use hollow_steps::behavior::BehaviorDefinition;
use hollow_steps::enemy::{Enemy, EnemyDefinition, Movement};
use hollow_steps::player::WorldBounds;
use macroquad::math::Vec2;

const BOUNDS: WorldBounds = WorldBounds::new(0.0, 1920.0, 540.0);
const DT: f32 = 1.0 / 120.0;
const PLAYER: Vec2 = Vec2::new(32.0, 48.0);
const PLAYER_Y: f32 = 540.0 - 24.0;
const X: f32 = 960.0;
const PERCH: f32 = 128.0;
const TRIGGER: f32 = 420.0;
const WARNING_SECS: f32 = 0.7;
const SPEED: f32 = 170.0;
const LIFETIME: f32 = 2.6;
const RANGE: f32 = SPEED * LIFETIME;
const DAMAGE: i32 = 10;

fn source(rest: f32) -> String {
    format!(
        r#"(initial_state: "watch", states: [
    (name: "watch", actions: [], transitions: [
        (target: "spit", condition: player_distance_less_than(420.0))]),
    (name: "spit", actions: [
        shoot_projectile(speed: 170.0, damage: 10, lifetime_secs: 2.6, size: (14.0, 14.0),
            aim: Horizontal, count: 1, spread_degrees: 0.0, telegraph_secs: 0.7),
        wait(seconds: {rest:?})], transitions: [
        (target: "watch", condition: action_finished)])])"#
    )
}

fn spitter(rest: f32, movement: Movement) -> Enemy {
    let definition = EnemyDefinition {
        name: "spitter".into(),
        health: 15,
        size: (36.0, 32.0),
        visual_size: None,
        contact_damage: 10,
        behavior: "spitter".into(),
        body: None,
        death_secs: 0.0,
        movement,
    };
    let behavior = Arc::new(BehaviorDefinition::from_ron(&source(rest)).unwrap());
    Enemy::from_definition(&definition, behavior, X, X, BOUNDS).unwrap()
}

fn floor_spitter() -> Enemy {
    spitter(1.3, Movement::Ground)
}

fn perched_spitter() -> Enemy {
    spitter(
        2.1,
        Movement::Flying {
            hover_height: PERCH,
            bob_amplitude: 0.0,
            bob_speed: 1.0,
            flap: None,
        },
    )
}

fn step(enemy: &mut Enemy, player: Vec2) {
    enemy.update_with_player_size(player, PLAYER, DT, BOUNDS);
}

/// Steps until a new shot leaves (one with nearly its whole life left), returning the seconds.
fn until_shot(enemy: &mut Enemy, player: Vec2) -> f32 {
    for tick in 1..1_200 {
        step(enemy, player);
        let new = enemy
            .behavior()
            .projectiles()
            .iter()
            .any(|shot| shot.remaining_secs > f64::from(LIFETIME - DT / 2.0));
        if new {
            return tick as f32 * DT;
        }
    }
    panic!("no shot");
}

/// Whether the next shot hits a player standing still at `player`, aimed at `aimed_at`.
fn shot_hits(mut enemy: Enemy, aimed_at: Vec2, player: Vec2) -> bool {
    until_shot(&mut enemy, aimed_at);
    for _ in 0..400 {
        step(&mut enemy, player);
        if let Some(hit) = enemy.attack_hit(player, PLAYER) {
            assert_eq!(hit.damage, DAMAGE);
            return true;
        }
    }
    false
}

#[test]
fn it_never_moves_from_its_spot() {
    for (mut enemy, y) in [
        (floor_spitter(), 540.0 - 16.0),
        (perched_spitter(), 540.0 - PERCH - 16.0),
    ] {
        for tick in 0..3_000 {
            let player = Vec2::new(X - 300.0 + (tick % 600) as f32, PLAYER_Y);
            step(&mut enemy, player);
            assert_eq!(enemy.position(), Vec2::new(X, y));
        }
    }
}

#[test]
fn it_holds_its_fire_until_the_player_is_near() {
    let mut enemy = floor_spitter();
    for _ in 0..600 {
        step(&mut enemy, Vec2::new(X - TRIGGER - 5.0, PLAYER_Y));
    }
    assert!(enemy.behavior().projectiles().is_empty());
    until_shot(&mut enemy, Vec2::new(X - TRIGGER + 5.0, PLAYER_Y));
}

#[test]
fn a_warning_comes_before_each_shot_and_the_shot_flies_level_toward_the_player() {
    for side in [-1.0, 1.0] {
        let mut enemy = floor_spitter();
        let player = Vec2::new(X + side * 300.0, PLAYER_Y - 100.0);
        step(&mut enemy, player);
        assert!(enemy.behavior().warning(enemy.size()).is_some());
        let seconds = until_shot(&mut enemy, player);
        assert!((seconds - WARNING_SECS).abs() < 0.05, "after {seconds}");
        let shot = &enemy.behavior().projectiles()[0];
        assert_eq!(shot.velocity, Vec2::new(side * SPEED, 0.0));
    }
}

#[test]
fn the_two_fire_at_different_rhythms() {
    let player = Vec2::new(X - 300.0, PLAYER_Y);
    for (mut enemy, period) in [(floor_spitter(), 2.0), (perched_spitter(), 2.8)] {
        until_shot(&mut enemy, player);
        let seconds = until_shot(&mut enemy, player);
        assert!((seconds - period).abs() < 0.05, "{seconds} for {period}");
    }
}

#[test]
fn a_low_shot_hits_a_player_who_stays_down_and_passes_under_one_who_jumps() {
    let standing = Vec2::new(X - 250.0, PLAYER_Y);
    assert!(shot_hits(floor_spitter(), standing, standing));
    let jumping = standing - Vec2::new(0.0, 40.0);
    assert!(!shot_hits(floor_spitter(), standing, jumping));
}

#[test]
fn a_high_shot_passes_over_the_floor_and_under_a_tapped_jump_but_not_a_full_one() {
    let standing = Vec2::new(X - 250.0, PLAYER_Y);
    assert!(!shot_hits(perched_spitter(), standing, standing));
    // A tap rises about 82 px; the shot's underside is 137 px up, the body's top 130.
    let tapped = standing - Vec2::new(0.0, 82.0);
    assert!(!shot_hits(perched_spitter(), standing, tapped));
    let full = standing - Vec2::new(0.0, 120.0);
    assert!(shot_hits(perched_spitter(), standing, full));
}

#[test]
fn a_shot_fades_at_the_end_of_its_range() {
    let mut enemy = floor_spitter();
    let near = Vec2::new(X - 300.0, PLAYER_Y);
    until_shot(&mut enemy, near);
    let away = Vec2::new(40.0, 100.0);
    let mut furthest = X;
    for _ in 0..600 {
        step(&mut enemy, away);
        if let Some(shot) = enemy.behavior().projectiles().first() {
            furthest = furthest.min(shot.position.x);
        }
    }
    assert!(enemy.behavior().projectiles().is_empty());
    assert!((X - furthest - RANGE).abs() < 3.0, "{}", X - furthest);
}

#[test]
fn two_hits_stop_it() {
    let mut enemy = floor_spitter();
    let player = Vec2::new(X - 200.0, PLAYER_Y);
    assert!(enemy.hit_for(1, 1.0, 10));
    assert!(enemy.hit_for(2, 1.0, 10));
    assert!(enemy.is_dead());
    for _ in 0..600 {
        step(&mut enemy, player);
        assert!(enemy.behavior().projectiles().is_empty());
    }
}
