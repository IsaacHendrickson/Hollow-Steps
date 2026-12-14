//! Crumbling platforms between the editor and play: unsaved until Save, played by Test room
//! before that, and back from the room file after Save. The world is a scratch copy of
//! `tests/fixtures`: the first room is 960 wide with its floor at 460 and its spawn at (180, 436).
use macroquad::math::Vec2;

use super::super::charm_tests::Scratch;
use super::super::puzzle_play_tests::DT;
use super::super::GameState;
use crate::editor::{RoomLayout, Selection};
use crate::player::PlayerInput;
use crate::room::{Room, RoomId};

fn game_in(scratch: &Scratch) -> GameState {
    let mut game = GameState::try_new(&scratch.0).expect("fixed test assets must load");
    for room in &mut game.rooms {
        room.enemies.clear();
        room.coins.clear();
    }
    game
}

/// The editor open on the first room with one platform dragged to (400..464, 360..376).
fn author_one(game: &mut GameState) {
    game.edit_room(RoomId::First).unwrap();
    let session = game.editor_mut().unwrap();
    session.draft.add_crumble().unwrap();
    session
        .draft
        .move_to(
            Selection::Crumble(0),
            Vec2::new(432.0, 368.0),
            &session.definitions,
        )
        .unwrap();
    session.dirty = true;
}

fn first_room(game: &GameState) -> &Room {
    game.rooms.iter().find(|r| r.id == RoomId::First).unwrap()
}

#[test]
fn a_platform_added_in_the_editor_is_unsaved_until_saved() {
    let scratch = Scratch::new();
    let mut game = game_in(&scratch);
    author_one(&mut game);
    assert!(game.editor_mut().unwrap().has_unsaved());
    assert!(first_room(&game).puzzles.crumbles().is_empty());

    game.save_editor().unwrap();
    assert!(!game.editor_mut().unwrap().has_unsaved());
    assert_eq!(first_room(&game).puzzles.crumbles().len(), 1);
}

#[test]
fn save_and_reload_gives_back_the_same_platform() {
    let scratch = Scratch::new();
    let mut game = game_in(&scratch);
    author_one(&mut game);
    let saved = game.editor_mut().unwrap().draft.layout.crumbles.clone();
    game.save_editor().unwrap();

    let mut reloaded = GameState::try_new(&scratch.0).expect("the saved world loads");
    let layout = RoomLayout::from_room(first_room(&reloaded));
    assert_eq!(layout.crumbles, saved);
    reloaded.edit_room(RoomId::First).unwrap();
    assert!(!reloaded.editor_mut().unwrap().has_unsaved());
}

#[test]
fn a_test_room_drops_the_player_and_the_next_one_finds_it_whole() {
    let scratch = Scratch::new();
    let mut game = game_in(&scratch);
    author_one(&mut game);
    let draft = game.editor_mut().unwrap().draft.clone();

    for _ in 0..2 {
        game.start_test_room().unwrap();
        assert!(game.room().puzzles.crumbles()[0].is_solid());
        let bounds = game.world_bounds();
        game.player.place_at(Vec2::new(432.0, 336.0), bounds);
        for _ in 0..90 {
            game.update(PlayerInput::default(), DT);
        }
        assert!(!game.room().puzzles.crumbles()[0].is_solid());
        assert!(game.player.position().y > 360.0, "dropped");
        game.end_test_room().unwrap();
    }
    assert_eq!(game.editor_mut().unwrap().draft, draft);
}

#[test]
fn a_deleted_platform_is_gone_after_save() {
    let scratch = Scratch::new();
    let mut game = game_in(&scratch);
    author_one(&mut game);
    game.save_editor().unwrap();
    let session = game.editor_mut().unwrap();
    session.draft.delete(Selection::Crumble(0)).unwrap();
    session.dirty = true;
    game.save_editor().unwrap();
    let reloaded = GameState::try_new(&scratch.0).expect("the saved world loads");
    assert!(first_room(&reloaded).puzzles.crumbles().is_empty());
}
