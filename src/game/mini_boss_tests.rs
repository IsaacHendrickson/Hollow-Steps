//! A boss in a room that is not the run's final boss room: the shape of a mini-boss piece
//! (`docs/boss-architecture.md`, "Mini-bosses"). Its exits are shut while it lives and open when it
//! falls, defeating it does not clear the run, the final boss still does, and a boss placed with
//! `min_tier: 1` is out of play at tier 0 and in play from tier 1.
//!
//! The world is the one of `run_tests` (the fixtures plus a hub, `final_boss_room: Boss`) with the
//! fixture's Ash Warden placed in `Second` as well. Nothing here reads `assets/`.
use super::charm_tests::Scratch;
use super::run_tests::{game_in, input, start_run, swing, world};
use super::tier_tests::{with_tier, RULES};
use super::*;
use crate::boss_special::BossSpecials;
use crate::run::{RunOutcome, RunPhase};

/// The fixture's boss, placed in `Second` (its floor is at y 400) from `min_tier` on.
fn mini_boss_room(min_tier: u32) -> String {
    format!(
        r#"(enemies: [], boss: Some((definition: "Ash Warden", position: (560.0, 376.0), min_tier: {min_tier})))"#
    )
}

/// A game whose profile is at `tier`, with a boss in `Second` from `min_tier` on.
fn game_with(tier: u32, min_tier: u32) -> (Scratch, GameState) {
    let scratch = world(100.0);
    scratch.write("difficulty.ron", RULES);
    scratch.write("rooms/second.ron", &mini_boss_room(min_tier));
    let mut game = game_in(&scratch);
    with_tier(&mut game, tier);
    (scratch, game)
}

/// A run in progress with the player in `Second`.
fn in_second(tier: u32, min_tier: u32) -> (Scratch, GameState) {
    let (scratch, mut game) = game_with(tier, min_tier);
    start_run(&mut game);
    game.current = RoomId::Second.index();
    (scratch, game)
}

fn boss_in(game: &GameState, id: RoomId) -> Option<&BossSpecials> {
    game.rooms[id.index()].boss_special.as_ref()
}

/// The player stands inside exit `index` of the current room for one short tick.
fn stand_in_exit(game: &mut GameState, index: usize) {
    let room = game.room();
    let zone = room.exits[index].zone(room.bounds);
    let bounds = game.world_bounds();
    game.player.place_on_floor(zone.center().x, bounds);
    game.update(input(), 0.01);
}

/// The boss of `id` one hit from defeat, with the player in reach of it.
fn stand_before_the_weakened_boss(game: &mut GameState, id: RoomId) {
    game.current = id.index();
    game.player.place_on_floor(520.0, game.world_bounds());
    let boss = game.rooms[id.index()].boss_special.as_mut().unwrap();
    boss.damage_boss(boss.health() - 1);
}

// ---- a boss that is not the final boss -------------------------------------------------------------

#[test]
fn a_boss_in_another_room_locks_every_exit_of_that_room_while_it_lives() {
    let (_scratch, mut game) = in_second(0, 0);
    assert!(game.room().exits_locked());
    assert!(game.room().exits.len() >= 2, "the fixture has two exits");
    for index in 0..game.room().exits.len() {
        stand_in_exit(&mut game, index);
        assert_eq!(game.room().id, RoomId::Second, "exit {index} stays shut");
    }
    game.update(input(), 1.0);
    assert!(
        game.room().exits_locked(),
        "time does not open them; only defeat does"
    );
    assert_eq!(game.room().id, RoomId::Second);
}

#[test]
fn defeating_a_boss_in_another_room_opens_every_exit_and_does_not_clear_the_run() {
    for index in 0..2 {
        let (_scratch, mut game) = in_second(0, 0);
        let target = game.room().exits[index].target_room;
        stand_before_the_weakened_boss(&mut game, RoomId::Second);

        game.update(swing(), 0.0);

        assert!(boss_in(&game, RoomId::Second).unwrap().is_defeated());
        assert!(!game.room().exits_locked(), "the boss fell");
        assert!(game.run_in_progress(), "the run goes on");
        assert!(game.run_result().is_none(), "no result screen");
        assert_eq!(game.run_phase(), Some(RunPhase::Running));
        assert_eq!((game.profile().tier, game.profile().cleared), (0, 0));

        stand_in_exit(&mut game, index);
        assert_eq!(game.room().id, target, "exit {index} opens");
    }
}

#[test]
fn the_final_boss_still_clears_the_run_after_a_boss_in_another_room_fell() {
    let (_scratch, mut game) = in_second(0, 0);
    stand_before_the_weakened_boss(&mut game, RoomId::Second);
    game.update(swing(), 0.0);
    assert!(game.run_in_progress());

    stand_before_the_weakened_boss(&mut game, RoomId::Boss);
    game.update(swing(), 0.0);

    let result = game.run_result().expect("the final boss ends the run");
    assert_eq!(result.outcome, RunOutcome::Cleared);
    assert_eq!((game.profile().tier, game.profile().cleared), (1, 1));
}

#[test]
fn a_boss_that_has_not_fallen_in_another_room_does_not_stop_the_final_boss_clearing() {
    let (_scratch, mut game) = in_second(0, 0);
    assert!(!boss_in(&game, RoomId::Second).unwrap().is_defeated());

    stand_before_the_weakened_boss(&mut game, RoomId::Boss);
    game.update(swing(), 0.0);

    assert_eq!(game.run_result().unwrap().outcome, RunOutcome::Cleared);
}

// ---- min_tier on a boss ----------------------------------------------------------------------------

#[test]
fn a_boss_with_min_tier_1_is_out_of_play_at_tier_0() {
    let (_scratch, mut game) = in_second(0, 1);
    assert!(boss_in(&game, RoomId::Second).is_none());
    assert!(
        !game.room().exits_locked(),
        "nothing to defeat, nothing shut"
    );
    for index in 0..game.room().exits.len() {
        let (_scratch, mut fresh) = in_second(0, 1);
        let target = fresh.room().exits[index].target_room;
        stand_in_exit(&mut fresh, index);
        assert_eq!(fresh.room().id, target, "exit {index} is open at tier 0");
    }
    game.update(input(), 1.0);
    assert!(boss_in(&game, RoomId::Second).is_none());
}

#[test]
fn a_boss_with_min_tier_1_is_in_play_at_tier_1_and_from_then_on() {
    for tier in [1, 2, 7] {
        let (_scratch, mut game) = in_second(tier, 1);
        assert!(boss_in(&game, RoomId::Second).is_some(), "tier {tier}");
        assert!(game.room().exits_locked(), "tier {tier}");
        stand_in_exit(&mut game, 0);
        assert_eq!(game.room().id, RoomId::Second, "tier {tier}: shut");
    }
}

#[test]
fn a_boss_with_min_tier_1_that_is_in_play_locks_and_unlocks_like_any_other() {
    let (_scratch, mut game) = in_second(1, 1);
    assert!(game.room().exits_locked());
    stand_before_the_weakened_boss(&mut game, RoomId::Second);

    game.update(swing(), 0.0);

    assert!(!game.room().exits_locked());
    assert!(
        game.run_in_progress(),
        "a boss in Second never clears the run"
    );
    stand_in_exit(&mut game, 1);
    assert_eq!(game.room().id, RoomId::Boss);
}

#[test]
fn a_boss_with_no_min_tier_is_in_play_at_tier_0() {
    let (_scratch, game) = in_second(0, 0);
    assert!(boss_in(&game, RoomId::Second).is_some());
}
