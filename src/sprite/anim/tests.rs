use std::collections::BTreeMap;

use super::*;

fn meta(names: &[&str]) -> SheetMeta {
    let animations: BTreeMap<String, Clip> = names
        .iter()
        .enumerate()
        .map(|(row, name)| {
            let clip = Clip {
                row: row as u32,
                ms: vec![100, 100, 100, 100],
                loops: !matches!(*name, "death" | "strike" | "recoil"),
            };
            ((*name).to_owned(), clip)
        })
        .collect();
    SheetMeta {
        size: (8, 8),
        anchor: (4, 8),
        top: 0,
        animations,
    }
}

const ALL: [&str; 7] = [
    "idle", "move", "hurt", "death", "windup", "strike", "recoil",
];

fn shown(meta: &SheetMeta, state: Creature) -> (String, usize) {
    let (clip, frame) = creature(meta, &state).expect("a frame");
    let name = meta
        .animations
        .iter()
        .find(|(_, c)| c.row == clip.row)
        .map(|(name, _)| name.clone());
    (name.expect("named"), frame)
}

#[test]
fn a_creature_shows_the_most_pressing_thing_it_is_doing() {
    let meta = meta(&ALL);
    let mut state = Creature {
        clock: 0.15,
        ..Creature::default()
    };
    let check = |state: Creature, name: &str, frame: usize| {
        assert_eq!(shown(&meta, state), (name.to_owned(), frame));
    };
    check(state, "idle", 1);
    state.moving = true;
    check(state, "move", 1);
    state.warning = true;
    check(state, "windup", 1);
    state.echo = Some(("recoil", 0.25));
    check(state, "recoil", 2);
    state.pose = Some(("strike", 9.0));
    check(state, "strike", 3);
    state.hurt = true;
    check(state, "hurt", 0);
    state.death = Some(0.5);
    check(state, "death", 2);
}

#[test]
fn unknown_poses_and_finished_echoes_fall_through() {
    let meta = meta(&ALL);
    let state = Creature {
        pose: Some(("nothing", 0.0)),
        echo: Some(("recoil", 9.0)),
        ..Creature::default()
    };
    assert_eq!(shown(&meta, state), ("idle".to_owned(), 0));
}

#[test]
fn the_player_is_hurt_when_health_drops_and_recovers() {
    let mut animator = HeroAnimator::default();
    let mut hero = Hero {
        health: 100,
        grounded: true,
        ..Hero::default()
    };
    animator.tick(&hero, 0.01);
    assert_eq!(animator.clip(), "idle");
    hero.health = 90;
    animator.tick(&hero, 0.01);
    assert_eq!(animator.clip(), "hurt");
    animator.tick(&hero, HERO_HURT_SECONDS);
    assert_eq!(animator.clip(), "idle");
    hero.health = 100;
    animator.tick(&hero, 0.01);
    assert_eq!(animator.clip(), "idle", "healing is not a hit");
}

#[test]
fn a_swing_beats_a_dash_which_beats_the_air_and_the_ground() {
    let mut animator = HeroAnimator::default();
    let mut hero = Hero {
        health: 100,
        grounded: true,
        running: true,
        ..Hero::default()
    };
    let step = |animator: &mut HeroAnimator, hero: &Hero| {
        animator.tick(hero, 0.01);
        animator.clip()
    };
    assert_eq!(step(&mut animator, &hero), "run");
    hero.grounded = false;
    assert_eq!(step(&mut animator, &hero), "fall");
    hero.rising = true;
    assert_eq!(step(&mut animator, &hero), "jump");
    hero.wall_slide = true;
    assert_eq!(step(&mut animator, &hero), "wall_slide");
    hero.healing = true;
    assert_eq!(step(&mut animator, &hero), "heal");
    hero.dash = Some(0.9);
    assert_eq!(step(&mut animator, &hero), "dash");
    hero.swing = Some((StrikeDirection::Down, 0.5));
    assert_eq!(step(&mut animator, &hero), "attack_down");
    // Gameplay-timed clips follow progress, not their own frame times.
    let meta = meta(&["idle", "attack_down"]);
    assert_eq!(animator.frame(&meta).map(|(_, frame)| frame), Some(2));
}
