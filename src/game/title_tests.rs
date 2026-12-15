//! The title screen through `GameState`: it holds the world still, Play and Settings and Quit,
//! and the pause menu's Exit coming back to it.
use std::path::Path;

use super::run_tests::{game_in, input, profile_path, start_run, world, HUB};
use super::settings_tests::{test_game, Config};
use super::*;
use crate::pause_menu::{PauseItem, PauseOutcome, PauseScreen};
use crate::profile::{self, Profile};
use crate::run::RunPhase;
use crate::settings;
use crate::title_menu::TitleItem;

const TICK: f32 = 1.0 / 120.0;

fn busy_input() -> PlayerInput {
    PlayerInput {
        move_axis: 1.0,
        jump_pressed: true,
        pickup_pressed: true,
        attack_pressed: true,
        jump_held: true,
        dash_pressed: true,
        ..PlayerInput::default()
    }
}

/// Exit from the pause menu, as `main.rs` does it.
fn exit_from_pause(game: &mut GameState) -> Result<(), String> {
    game.press_escape();
    assert_eq!(game.pause_activate(PauseItem::Exit), PauseOutcome::Exit);
    game.exit_to_title()
}

#[test]
fn a_new_game_starts_in_play_until_the_title_is_opened() {
    let mut game = test_game();
    assert!(!game.title_open() && !game.is_paused());
    game.open_title();
    assert!(game.title_open() && game.is_paused());
    assert_eq!(game.title_menu().selected_item(), TitleItem::Play);
}

#[test]
fn the_title_does_not_step_the_world() {
    let mut game = test_game();
    game.rooms[0].coins = vec![Coin {
        position: game.player.position(),
    }];
    let player = game.player.clone();
    let enemy = game.room().enemies[0].position();
    game.open_title();
    for delta in [TICK, 10.0, 0.0, f32::NAN, f32::INFINITY] {
        for _ in 0..30 {
            game.update(busy_input(), delta);
        }
    }
    assert_eq!(game.player, player);
    assert_eq!(game.room().enemies[0].position(), enemy);
    assert_eq!(game.coin_count(), 0);
    assert!(game.take_events().is_empty());
    assert_eq!(game.shake_offset(), Vec2::ZERO);
}

#[test]
fn escape_the_inventory_and_the_map_do_nothing_on_the_title() {
    let mut game = test_game();
    game.open_title();
    game.press_escape();
    game.toggle_inventory();
    game.toggle_map();
    assert!(game.title_open());
    assert!(!game.pause_menu().is_open() && !game.inventory_open() && !game.map_open());
}

#[test]
fn opening_the_title_closes_what_was_open() {
    let mut game = test_game();
    game.toggle_inventory();
    game.open_title();
    assert!(!game.inventory_open());
}

#[test]
fn play_leads_to_the_hub_with_the_profile_intact() {
    let scratch = world(100.0);
    let kept = Profile {
        coins: 77,
        tier: 2,
        cleared: 2,
        ..Profile::default()
    };
    profile::save(&profile_path(&scratch), &kept).unwrap();
    let mut game = game_in(&scratch);
    game.open_title();
    assert_eq!(game.title_activate_selected(), TitleOutcome::Continue);
    assert!(!game.title_open() && !game.is_paused());
    assert!(game.in_hub());
    assert_eq!(game.room().id, HUB);
    assert_eq!(*game.profile(), kept);
    game.update(input(), TICK);
    assert_eq!(game.run_phase(), Some(RunPhase::Hub));
}

#[test]
fn quit_is_left_to_the_front_end_and_the_other_buttons_are_not() {
    let mut game = test_game();
    game.open_title();
    game.title_step(-1);
    assert_eq!(game.title_menu().selected_item(), TitleItem::Quit);
    assert_eq!(game.title_activate_selected(), TitleOutcome::Quit);
    assert!(game.title_open(), "the game itself did nothing");
    assert_eq!(game.title_activate(TitleItem::Play), TitleOutcome::Continue);
    // The buttons are not there during play.
    assert_eq!(game.title_activate(TitleItem::Quit), TitleOutcome::Continue);
}

#[test]
fn settings_opens_the_settings_screen_and_leaving_it_returns_to_the_title() {
    for leave_by_back in [true, false] {
        let config = Config::new();
        let mut game = test_game();
        game.use_settings_file(config.file()).unwrap();
        game.open_title();
        game.title_hover(TitleItem::Settings);
        game.title_activate_selected();
        assert_eq!(game.pause_menu().screen(), Some(PauseScreen::Settings));
        assert_eq!(game.pause_menu().selected_item(), Some(PauseItem::Back));
        assert!(game.title_open() && game.is_paused());
        // The title's buttons do not answer underneath it.
        game.title_step(1);
        assert_eq!(game.title_activate(TitleItem::Play), TitleOutcome::Continue);
        assert!(game.title_open());
        assert_eq!(game.title_menu().selected_item(), TitleItem::Settings);

        game.pause_hover(PauseItem::Volume);
        game.pause_step_slot(-1);
        if leave_by_back {
            assert_eq!(game.pause_activate(PauseItem::Back), PauseOutcome::Continue);
        } else {
            game.press_escape();
        }
        assert!(game.title_open());
        assert!(!game.pause_menu().is_open(), "not the pause menu's main");
        assert_eq!(settings::load(&config.file()).0.master_volume, 95);
    }
}

#[test]
fn after_settings_from_the_title_the_pause_menu_leads_back_to_itself_again() {
    let mut game = test_game();
    game.open_title();
    game.title_activate(TitleItem::Settings);
    game.press_escape();
    game.title_activate(TitleItem::Play);
    game.press_escape();
    game.pause_activate(PauseItem::Settings);
    game.pause_activate(PauseItem::Back);
    assert_eq!(game.pause_menu().screen(), Some(PauseScreen::Main));
}

#[test]
fn exit_in_a_run_banks_the_coins_as_abandoned_and_lands_on_the_title() {
    let scratch = world(50.0);
    let mut game = game_in(&scratch);
    start_run(&mut game);
    game.coin_count = 8;
    assert_eq!(exit_from_pause(&mut game), Ok(()));

    assert!(game.title_open());
    assert!(!game.pause_menu().is_open());
    assert_eq!(game.run_result(), None, "no result screen in the way");
    assert!(game.in_hub());
    assert_eq!(game.room().id, HUB);
    assert_eq!(game.coin_count(), 0);
    assert_eq!(game.profile().coins, 4);
    assert_eq!(profile::load(&profile_path(&scratch)).0.coins, 4);

    game.title_activate(TitleItem::Play);
    game.update(input(), TICK);
    assert_eq!(game.run_phase(), Some(RunPhase::Hub));
    assert_eq!(game.profile().coins, 4, "banked once");
}

#[test]
fn exit_in_the_hub_lands_on_the_title_and_banks_nothing() {
    let scratch = world(100.0);
    let mut game = game_in(&scratch);
    assert_eq!(exit_from_pause(&mut game), Ok(()));
    assert!(game.title_open() && game.in_hub());
    assert_eq!(*game.profile(), Profile::default());
    assert!(!profile_path(&scratch).exists());
}

#[test]
fn exit_says_when_the_abandoned_runs_coins_were_not_saved() {
    let scratch = world(100.0);
    let mut game = game_in(&scratch);
    start_run(&mut game);
    game.coin_count = 3;
    // A folder where the profile file should be: the save fails.
    std::fs::create_dir_all(profile_path(&scratch)).unwrap();
    let error = exit_from_pause(&mut game).unwrap_err();
    assert!(error.starts_with("Profile not saved"), "{error}");
    assert!(game.title_open());
    assert_eq!(game.profile().coins, 3, "kept for this session");
}

#[test]
fn exit_in_a_test_room_goes_back_to_the_editor() {
    let scratch = world(100.0);
    let mut game = game_in(&scratch);
    start_run(&mut game);
    game.coin_count = 6;
    game.toggle_editor().unwrap();
    game.start_test_room().unwrap();
    assert_eq!(exit_from_pause(&mut game), Ok(()));
    assert!(!game.title_open() && !game.testing_room());
    assert!(game.editor().is_some());
    assert!(!game.pause_menu().is_open());
    assert_eq!(game.profile().coins, 0, "the parked run goes on");
}

#[test]
fn with_no_hub_exit_lands_on_the_title_and_play_carries_on() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut game = GameState::try_new(&fixtures).unwrap();
    let player = game.player.clone();
    assert_eq!(exit_from_pause(&mut game), Ok(()));
    assert!(game.title_open());
    game.title_activate(TitleItem::Play);
    assert!(!game.is_paused());
    assert_eq!(game.player, player);
}
