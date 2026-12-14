//! Crumbling platforms through `GameState::update`. The first sample room is 960 wide with its
//! floor at y = 460; the player is 32 by 48. Platforms are put into the live room through its
//! layout, the way Test room builds them, with enemies and coins cleared.
use std::path::Path;

use macroquad::math::{Rect, Vec2};

use super::super::puzzle_play_tests::{walk, walk_right, DT};
use super::super::GameState;
use crate::crumble::{CrumblePhase, CrumblePlacement};
use crate::editor::RoomLayout;
use crate::player::PlayerInput;
use crate::room::RoomId;

const LEDGE: Rect = Rect {
    x: 400.0,
    y: 360.0,
    w: 64.0,
    h: 16.0,
};
/// The player's center standing on `LEDGE`.
const ON_LEDGE: f32 = LEDGE.y - 24.0;
/// The player's center standing on the floor.
const ON_FLOOR: f32 = 460.0 - 24.0;

fn game() -> GameState {
    let mut game =
        GameState::try_new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))
            .expect("fixed test assets must load");
    game.rooms[0].enemies.clear();
    game.rooms[0].coins.clear();
    game
}

/// The first room with a platform at `rect`: 0.5 s delay, back after 2 s.
fn with_platform(game: &mut GameState, rect: Rect) {
    let mut layout = RoomLayout::from_room(&game.rooms[0]);
    layout.crumbles = vec![CrumblePlacement {
        rect: (rect.x, rect.y, rect.w, rect.h),
        delay_seconds: 0.5,
        respawn_seconds: 2.0,
    }];
    layout.apply(&mut game.rooms[0]).unwrap();
}

fn put(game: &mut GameState, x: f32, y: f32) {
    let bounds = game.world_bounds();
    game.player.place_at(Vec2::new(x, y), bounds);
}

fn idle(game: &mut GameState, ticks: u32) {
    for _ in 0..ticks {
        game.update(PlayerInput::default(), DT);
    }
}

fn phase(game: &GameState) -> CrumblePhase {
    game.rooms[0].puzzles.crumbles()[0].phase()
}

fn gone(game: &GameState) -> bool {
    !game.rooms[0].puzzles.crumbles()[0].is_solid()
}

/// A game with the ledge and the player standing on it, its countdown just started.
fn standing_on_it() -> GameState {
    let mut game = game();
    with_platform(&mut game, LEDGE);
    put(&mut game, 432.0, ON_LEDGE);
    idle(&mut game, 1);
    assert!(game.player.is_grounded());
    assert!(matches!(phase(&game), CrumblePhase::Counting { .. }));
    game
}

#[test]
fn it_holds_the_player_for_the_delay_then_drops_them_and_comes_back() {
    let mut game = standing_on_it();
    idle(&mut game, 59);
    assert!(!gone(&game));
    assert_eq!(game.player.position().y, ON_LEDGE);
    idle(&mut game, 1);
    assert!(gone(&game));
    idle(&mut game, 1);
    assert!(!game.player.is_grounded(), "nothing holds them");
    idle(&mut game, 120);
    assert_eq!(game.player.position().y, ON_FLOOR);
    idle(&mut game, 119);
    assert_eq!(phase(&game), CrumblePhase::Ready, "back after 2 s");
}

#[test]
fn a_jump_over_it_without_landing_does_not_start_it() {
    let mut game = game();
    // A low block to clear: its top 20 px above the floor.
    let low = Rect::new(400.0, 440.0, 64.0, 16.0);
    with_platform(&mut game, low);
    put(&mut game, 330.0, ON_FLOOR);
    let jump = PlayerInput {
        move_axis: 1.0,
        jump_pressed: true,
        jump_held: true,
        ..PlayerInput::default()
    };
    game.update(jump, DT);
    let held = PlayerInput {
        jump_pressed: false,
        ..jump
    };
    for _ in 0..200 {
        game.update(held, DT);
        assert_eq!(phase(&game), CrumblePhase::Ready);
    }
    assert!(
        game.player.position().x - 16.0 > low.right(),
        "it is behind"
    );
}

#[test]
fn a_landing_that_jumps_away_at_once_still_counts() {
    let mut game = game();
    with_platform(&mut game, LEDGE);
    put(&mut game, 432.0, ON_LEDGE - 2.0);
    // The press is buffered and takes the player off again on the tick they touch down.
    let press = PlayerInput {
        jump_pressed: true,
        ..PlayerInput::default()
    };
    game.update(press, DT);
    let mut ticks = 1;
    while phase(&game) == CrumblePhase::Ready && ticks < 30 {
        idle(&mut game, 1);
        ticks += 1;
    }
    assert!(matches!(phase(&game), CrumblePhase::Counting { .. }));
    assert!(!game.player.is_grounded(), "already off again");
    idle(&mut game, 1);
    assert!(game.player.position().y < ON_LEDGE, "going up");
}

#[test]
fn walking_off_leaves_the_countdown_running() {
    let mut game = standing_on_it();
    walk_right(&mut game, 30);
    assert!(game.player.position().x - 16.0 > LEDGE.right(), "off it");
    idle(&mut game, 30);
    assert!(gone(&game));
}

#[test]
fn it_waits_to_come_back_while_the_player_stands_in_its_space() {
    let mut game = game();
    let low = Rect::new(400.0, 420.0, 64.0, 16.0);
    with_platform(&mut game, low);
    put(&mut game, 432.0, low.y - 24.0);
    idle(&mut game, 62);
    assert!(gone(&game));
    idle(&mut game, 600);
    assert!(gone(&game), "the player stands where it was");
    assert_eq!(game.player.position().y, ON_FLOOR, "and is not moved");
    for _ in 0..60 {
        game.update(walk(-1.0), DT);
    }
    assert_eq!(phase(&game), CrumblePhase::Ready);
}

#[test]
fn a_zero_delta_holds_it_and_a_huge_one_drops_it_once() {
    let mut game = standing_on_it();
    for _ in 0..200 {
        game.update(PlayerInput::default(), 0.0);
    }
    assert!(!gone(&game));
    game.update(PlayerInput::default(), 1.0e6);
    assert!(gone(&game));
    assert!(game.player.position().y <= ON_FLOOR);
}

#[test]
fn play_never_changes_the_layout() {
    let mut game = game();
    with_platform(&mut game, LEDGE);
    let before = RoomLayout::from_room(&game.rooms[0]);
    put(&mut game, 432.0, ON_LEDGE);
    idle(&mut game, 90);
    assert!(gone(&game));
    assert_eq!(RoomLayout::from_room(&game.rooms[0]), before);
}

#[test]
fn entering_the_room_again_finds_it_whole() {
    let mut game = standing_on_it();
    idle(&mut game, 70);
    assert!(gone(&game));
    let exit_from_second = game
        .rooms
        .iter()
        .find(|room| room.id == RoomId::Second)
        .unwrap()
        .exits
        .iter()
        .find(|exit| exit.target_room == RoomId::First)
        .copied()
        .unwrap();
    game.use_exit(exit_from_second);
    assert_eq!(game.room().id, RoomId::First);
    assert_eq!(phase(&game), CrumblePhase::Ready);
}

#[test]
fn a_reload_keeps_the_platform_and_its_countdown() {
    let mut game = standing_on_it();
    idle(&mut game, 30);
    let before = phase(&game);
    game.reload_rooms().unwrap();
    assert_eq!(phase(&game), before);
    assert_eq!(game.rooms[0].puzzles.crumbles().len(), 1);
}
