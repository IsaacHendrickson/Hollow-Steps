//! The Settings screen's sliders and toggle through `GameState`: keys, mouse, both ends, and
//! saving when the screen is left.
use macroquad::math::{Rect, Vec2};

use super::settings_tests::{test_game, Config};
use super::*;
use crate::pause_menu::{setting_rects, value_rect, PauseItem, PauseOutcome, PauseScreen};
use crate::settings;

const VIEW: Vec2 = Vec2::new(960.0, 540.0);

/// A game on the Settings screen, saving to `config`.
fn on_settings(config: &Config) -> GameState {
    let mut game = test_game();
    game.use_settings_file(config.file()).unwrap();
    game.press_escape();
    game.pause_activate(PauseItem::Settings);
    assert_eq!(game.pause_menu().screen(), Some(PauseScreen::Settings));
    game
}

fn row(item: PauseItem) -> Rect {
    setting_rects(PauseScreen::Settings, VIEW)
        .into_iter()
        .find(|(other, _)| *other == item)
        .map(|(_, rect)| rect)
        .unwrap()
}

/// A point `fraction` of the way along the track of `item`.
fn on_track(item: PauseItem, fraction: f32) -> Vec2 {
    let track = value_rect(row(item));
    Vec2::new(track.x + track.w * fraction, track.center().y)
}

#[test]
fn left_and_right_move_a_slider_in_steps_of_5_and_stop_at_both_ends() {
    let config = Config::new();
    let mut game = on_settings(&config);
    for (item, value) in [(PauseItem::Volume, 0), (PauseItem::ScreenShake, 1)] {
        let percent = |game: &GameState| {
            [game.settings().master_volume, game.settings().shake_percent][value]
        };
        game.pause_hover(item);
        game.pause_step_slot(1);
        assert_eq!(percent(&game), 100, "already at the top");
        game.pause_step_slot(-1);
        assert_eq!(percent(&game), 95);
        for _ in 0..40 {
            game.pause_step_slot(-1);
        }
        assert_eq!(percent(&game), 0);
        game.pause_step_slot(1);
        assert_eq!(percent(&game), 5);
    }
    assert!(!game.settings().fullscreen);
}

#[test]
fn enter_or_a_click_switches_fullscreen_and_left_and_right_do_not() {
    let config = Config::new();
    let mut game = on_settings(&config);
    game.pause_hover(PauseItem::Fullscreen);
    game.pause_step_slot(1);
    game.pause_step_slot(-1);
    assert!(!game.settings().fullscreen);
    assert_eq!(game.pause_activate_selected(), PauseOutcome::Continue);
    assert!(game.settings().fullscreen);
    assert_eq!(
        game.pause_activate(PauseItem::Fullscreen),
        PauseOutcome::Continue
    );
    assert!(!game.settings().fullscreen);
}

#[test]
fn a_press_on_a_track_sets_the_value_and_dragging_follows_the_mouse_until_release() {
    let config = Config::new();
    let mut game = on_settings(&config);
    let start = on_track(PauseItem::Volume, 0.5);
    assert!(game.pause_slider_pointer(VIEW, start, true, true));
    assert_eq!(game.settings().master_volume, 50);
    assert_eq!(game.pause_menu().selected_item(), Some(PauseItem::Volume));

    // Held: it follows the mouse along, past both ends and off the row.
    let below = Vec2::new(on_track(PauseItem::Volume, 0.25).x, 500.0);
    assert!(game.pause_slider_pointer(VIEW, below, false, true));
    assert_eq!(game.settings().master_volume, 25);
    assert!(game.pause_slider_pointer(VIEW, Vec2::ZERO, false, true));
    assert_eq!(game.settings().master_volume, 0);
    assert!(game.pause_slider_pointer(VIEW, VIEW, false, true));
    assert_eq!(game.settings().master_volume, 100);
    assert_eq!(game.settings().shake_percent, 100, "only the grabbed one");

    // Released: moving does nothing more.
    assert!(!game.pause_slider_pointer(VIEW, start, false, false));
    assert!(!game.pause_slider_pointer(VIEW, start, false, true));
    assert_eq!(game.settings().master_volume, 100);

    // A click shorter than a frame still counts.
    let shake = on_track(PauseItem::ScreenShake, 0.0);
    assert!(game.pause_slider_pointer(VIEW, shake, true, false));
    assert_eq!(game.settings().shake_percent, 0);
}

#[test]
fn a_press_anywhere_else_grabs_nothing() {
    let config = Config::new();
    let mut game = on_settings(&config);
    let label = Vec2::new(
        row(PauseItem::Volume).x + 5.0,
        row(PauseItem::Volume).y + 5.0,
    );
    let toggle = on_track(PauseItem::Fullscreen, 0.5);
    for point in [label, toggle, Vec2::ZERO] {
        assert!(!game.pause_slider_pointer(VIEW, point, true, true));
    }
    assert_eq!(*game.settings(), settings::Settings::default());
    // And not on the main screen or with the menu closed.
    game.press_escape();
    let track = on_track(PauseItem::Volume, 0.5);
    assert!(!game.pause_slider_pointer(VIEW, track, true, true));
    game.press_escape();
    assert!(!game.pause_slider_pointer(VIEW, track, true, true));
    assert_eq!(game.settings().master_volume, 100);
}

#[test]
fn changes_apply_at_once_and_are_saved_when_the_screen_is_left() {
    for leave_by_back in [true, false] {
        let config = Config::new();
        let mut game = on_settings(&config);
        game.pause_hover(PauseItem::Volume);
        game.pause_step_slot(-4);
        game.pause_activate(PauseItem::Fullscreen);
        assert_eq!(game.settings().master_volume, 80);
        assert!(!config.file().exists(), "not while the screen is open");

        if leave_by_back {
            game.pause_activate(PauseItem::Back);
        } else {
            game.press_escape();
        }
        assert_eq!(game.pause_menu().screen(), Some(PauseScreen::Main));
        let (saved, problem) = settings::load(&config.file());
        assert_eq!(problem, None);
        assert_eq!(&saved, game.settings());
    }
}

#[test]
fn closing_the_program_on_the_settings_screen_saves_too() {
    let config = Config::new();
    let mut game = on_settings(&config);
    game.pause_hover(PauseItem::ScreenShake);
    game.pause_step_slot(-1);
    game.abandon_run_on_exit();
    assert_eq!(settings::load(&config.file()).0.shake_percent, 95);
}

#[test]
fn a_visit_that_changes_nothing_writes_nothing() {
    let config = Config::new();
    let mut game = on_settings(&config);
    game.pause_hover(PauseItem::Volume);
    game.pause_step_slot(1);
    game.press_escape();
    assert!(!config.file().exists());
}
