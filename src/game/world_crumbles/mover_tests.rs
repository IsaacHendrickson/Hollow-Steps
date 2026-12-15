//! Moving platforms through `GameState::update`. The first sample room is 960 wide with its floor
//! at y = 460; the player is 32 by 48.
use std::path::Path;

use macroquad::math::Vec2;

use super::super::charm_tests::Scratch;
use super::super::puzzle_play_tests::DT;
use super::super::GameState;
use crate::editor::{RoomLayout, Selection};
use crate::moving::MovingPlatformPlacement;
use crate::player::PlayerInput;
use crate::room::RoomId;

/// A game with a platform going right from (400, 360) in the first room, and the player on it.
fn riding() -> GameState {
    let mut game =
        GameState::try_new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))
            .expect("fixed test assets must load");
    game.rooms[0].enemies.clear();
    game.rooms[0].coins.clear();
    let mut layout = RoomLayout::from_room(&game.rooms[0]);
    layout.movers = vec![MovingPlatformPlacement {
        rect: (400.0, 360.0, 64.0, 16.0),
        to: (640.0, 360.0),
        speed: 120.0,
        pause_seconds: 0.0,
    }];
    layout.apply(&mut game.rooms[0]).unwrap();
    let bounds = game.world_bounds();
    game.player.place_at(Vec2::new(432.0, 336.0), bounds);
    game
}

fn idle(game: &mut GameState, ticks: u32) {
    for _ in 0..ticks {
        game.update(PlayerInput::default(), DT);
    }
}

#[test]
fn the_game_carries_the_player_and_keeps_the_room_file() {
    let mut game = riding();
    let layout = RoomLayout::from_room(&game.rooms[0]);
    idle(&mut game, 120);
    let x = game.rooms[0].puzzles.movers()[0].rect().x;
    assert!((x - 520.0).abs() < 0.05, "{x}");
    assert!((game.player.position().x - 552.0).abs() < 0.05);
    assert!(game.player.is_grounded());
    assert_eq!(RoomLayout::from_room(&game.rooms[0]), layout);
}

#[test]
fn entering_the_room_puts_the_platform_back_at_its_start() {
    let mut game = riding();
    idle(&mut game, 60);
    game.edit_room(RoomId::First).unwrap();
    assert_eq!(game.rooms[0].puzzles.movers()[0].rect().x, 400.0);
}

#[test]
fn an_edited_platform_is_played_by_test_room_saved_reloaded_and_deleted() {
    let scratch = Scratch::new();
    let mut game = GameState::try_new(&scratch.0).expect("fixed test assets must load");
    game.edit_room(RoomId::First).unwrap();
    let session = game.editor_mut().unwrap();
    session.draft.add_mover().unwrap();
    session
        .drag_selection(Selection::Mover(0), Vec2::new(432.0, 368.0))
        .unwrap();
    session
        .drag_selection(Selection::MoverEnd(0), Vec2::new(432.0, 248.0))
        .unwrap();
    assert!(session.has_unsaved());
    let draft = session.draft.clone();
    assert!(game.rooms[0].puzzles.movers().is_empty());

    for _ in 0..2 {
        game.start_test_room().unwrap();
        assert_eq!(game.room().puzzles.movers()[0].rect().y, 360.0);
        idle(&mut game, 90);
        assert!(game.room().puzzles.movers()[0].rect().y < 330.0, "it moves");
        game.end_test_room().unwrap();
    }
    assert_eq!(game.editor_mut().unwrap().draft, draft);

    game.save_editor().unwrap();
    let mut reloaded = GameState::try_new(&scratch.0).expect("the saved world loads");
    reloaded.edit_room(RoomId::First).unwrap();
    let session = reloaded.editor_mut().unwrap();
    assert!(!session.has_unsaved());
    assert_eq!(session.draft.layout.movers, draft.layout.movers);
    session.draft.delete(Selection::Mover(0)).unwrap();
    session.dirty = true;
    reloaded.save_editor().unwrap();
    let again = GameState::try_new(&scratch.0).expect("the saved world loads");
    assert!(again.rooms[0].puzzles.movers().is_empty());
}
