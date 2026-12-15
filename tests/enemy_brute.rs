//! The Brute's loop: a slow patrol, a long warning, one hard slam around itself, then an opening
//! while it recovers. The slam is a `lunge` of speed 0, so a hit that knocks the Brute back
//! during it stays where it put it (`slam_down` would snap it back). Built from inline
//! definitions that mirror the shipped shape, so editing the shipped RON never breaks these.

use std::sync::Arc;

use hollow_steps::behavior::BehaviorDefinition;
use hollow_steps::enemy::{Enemy, EnemyDefinition};
use hollow_steps::player::WorldBounds;
use macroquad::math::Vec2;

const BOUNDS: WorldBounds = WorldBounds::new(0.0, 1440.0, 540.0);
const DT: f32 = 1.0 / 120.0;
const PLAYER: Vec2 = Vec2::new(32.0, 48.0);
const PLAYER_Y: f32 = 540.0 - 24.0;
const RANGE: (f32, f32) = (560.0, 880.0);
const TRIGGER: f32 = 100.0;
const WARNING_SECS: f32 = 1.1;
const ACTIVE_SECS: f32 = 0.2;
const RECOVERY_SECS: f32 = 1.2;
const DAMAGE: i32 = 20;
/// Half the slam box's width plus half the player's: further than this it cannot connect.
const SLAM_REACH: f32 = 88.0 + 16.0;

const BRUTE: &str = r#"(initial_state: "guard", states: [
    (name: "guard", actions: [patrol(speed: 35.0)], transitions: [
        (target: "slam", condition: player_distance_less_than(100.0))]),
    (name: "slam", actions: [
        lunge(speed: 0.0, duration_secs: 0.2, attack: (shape: Rect, offset: (0.0, 14.0),
            size: (176.0, 56.0), damage: 20, knockback: (0.0, -260.0), active_secs: 0.2),
            recovery_secs: 1.2, telegraph_secs: 1.1)], transitions: [
        (target: "guard", condition: action_finished)])])"#;

fn brute() -> Enemy {
    let definition = EnemyDefinition {
        name: "brute".into(),
        health: 60,
        size: (56.0, 72.0),
        visual_size: None,
        contact_damage: 10,
        behavior: "brute".into(),
        body: None,
        death_secs: 0.0,
        movement: Default::default(),
    };
    let behavior = Arc::new(BehaviorDefinition::from_ron(BRUTE).unwrap());
    Enemy::from_definition(&definition, behavior, RANGE.0, RANGE.1, BOUNDS).unwrap()
}

fn step(enemy: &mut Enemy, player: Vec2) {
    enemy.update_with_player_size(player, PLAYER, DT, BOUNDS);
}

fn state(enemy: &Enemy) -> String {
    enemy.behavior().state_name().to_owned()
}

/// A player standing on the floor `ahead` px to the right of the enemy.
fn beside(enemy: &Enemy, ahead: f32) -> Vec2 {
    Vec2::new(enemy.position().x + ahead, PLAYER_Y)
}

/// The enemy just after its warning began, with the player `ahead` px away.
fn winding_up(ahead: f32) -> Enemy {
    let mut enemy = brute();
    let player = beside(&enemy, ahead);
    step(&mut enemy, player);
    assert_eq!(state(&enemy), "slam");
    enemy
}

/// Whether a slam hits, and after how long, for a player who stays at `player`.
fn slam_hit(enemy: &mut Enemy, player: Vec2) -> Option<f32> {
    let mut seconds = 0.0;
    while state(enemy) == "slam" && seconds < 4.0 {
        step(enemy, player);
        seconds += DT;
        if let Some(hit) = enemy.attack_hit(player, PLAYER) {
            assert_eq!(hit.damage, DAMAGE);
            return Some(seconds);
        }
    }
    None
}

#[test]
fn it_walks_its_range_slowly_while_the_player_is_away() {
    let mut enemy = brute();
    let far = Vec2::new(40.0, PLAYER_Y);
    let mut last = enemy.position().x;
    for _ in 0..3_600 {
        step(&mut enemy, far);
        let x = enemy.position().x;
        assert!((RANGE.0..=RANGE.1).contains(&x), "{x}");
        assert!((x - last).abs() <= 35.0 * DT + 0.001);
        last = x;
        assert_eq!(state(&enemy), "guard");
    }
}

#[test]
fn it_slams_only_at_a_player_who_is_close() {
    let mut enemy = brute();
    let player = beside(&enemy, TRIGGER + 2.0);
    step(&mut enemy, player);
    assert_eq!(state(&enemy), "guard");
    let player = beside(&enemy, TRIGGER - 2.0);
    step(&mut enemy, player);
    assert_eq!(state(&enemy), "slam");
}

#[test]
fn a_player_who_stays_in_front_or_behind_is_hit_after_the_long_warning() {
    for ahead in [70.0, -70.0] {
        let mut enemy = winding_up(ahead);
        let player = beside(&enemy, ahead);
        let at = slam_hit(&mut enemy, player).expect("hit");
        assert!((at - WARNING_SECS).abs() < 0.05, "hit after {at}");
    }
}

#[test]
fn the_warning_is_drawn_and_holds_the_enemy_still() {
    let mut enemy = winding_up(70.0);
    let player = beside(&enemy, 70.0);
    let held = enemy.position();
    let mut warned = 0;
    while enemy.behavior().attack_warning().is_some() {
        assert_eq!(enemy.position(), held);
        step(&mut enemy, player);
        warned += 1;
        assert!(warned < 400, "the warning ends");
    }
    assert!((warned as f32 * DT - WARNING_SECS).abs() < 0.05);
}

#[test]
fn stepping_back_or_jumping_during_the_warning_avoids_the_slam() {
    for player_at in [
        Vec2::new(SLAM_REACH + 6.0, PLAYER_Y),
        Vec2::new(70.0, PLAYER_Y - 60.0),
    ] {
        let mut enemy = winding_up(70.0);
        let player = Vec2::new(enemy.position().x + player_at.x, player_at.y);
        assert_eq!(slam_hit(&mut enemy, player), None, "{player_at:?}");
    }
}

#[test]
fn it_is_open_while_it_recovers_and_then_slams_again_at_a_player_who_stayed() {
    let mut enemy = winding_up(70.0);
    let player = beside(&enemy, 70.0);
    slam_hit(&mut enemy, player).expect("hit");
    let held = enemy.position();
    let mut open = 0.0;
    while enemy.attack_hit(player, PLAYER).is_some() {
        step(&mut enemy, player);
    }
    // Recovering: no attack, no movement, and a hit takes health.
    while state(&enemy) == "slam" {
        assert_eq!(enemy.attack_hit(player, PLAYER), None);
        assert_eq!(enemy.position(), held);
        step(&mut enemy, player);
        open += DT;
    }
    assert!(
        (open - RECOVERY_SECS).abs() < ACTIVE_SECS,
        "open for {open}"
    );
    step(&mut enemy, player);
    assert_eq!(state(&enemy), "slam");
    assert!(enemy.behavior().attack_warning().is_some());
}

#[test]
fn a_hit_during_the_slam_knocks_it_back_for_good() {
    let mut enemy = winding_up(70.0);
    let player = beside(&enemy, 70.0);
    let before = enemy.position().x;
    assert!(enemy.hit_for(1, -1.0, 10));
    for _ in 0..120 {
        step(&mut enemy, player);
    }
    assert!(enemy.position().x < before - 20.0, "{}", enemy.position().x);
    assert_eq!(enemy.health(), 50);
}
