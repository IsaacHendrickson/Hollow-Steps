//! The Settings screen's value rows: where they are, how the selection moves through them and
//! what the mouse finds. What they change is tested through `GameState`
//! (`game::settings_screen_tests`); the keybind rows are tested in `tests`.
use macroquad::math::{Rect, Vec2};

use super::*;
use crate::settings::Slider;

const VIEW: Vec2 = Vec2::new(960.0, 540.0);
const ROWS: [PauseItem; 4] = [
    PauseItem::Volume,
    PauseItem::ScreenShake,
    PauseItem::Fullscreen,
    PauseItem::ReduceFlashing,
];

fn settings_menu() -> PauseMenu {
    let mut menu = PauseMenu::default();
    menu.escape();
    menu.activate(PauseItem::Settings);
    menu
}

fn rects() -> Vec<(PauseItem, Rect)> {
    setting_rects(PauseScreen::Settings, VIEW)
}

#[test]
fn only_the_settings_screen_has_value_rows() {
    assert_eq!(PauseScreen::Settings.setting_rows(), ROWS);
    for screen in [
        PauseScreen::Main,
        PauseScreen::RunMain,
        PauseScreen::Confirm,
    ] {
        assert!(screen.setting_rows().is_empty());
        assert!(setting_rects(screen, VIEW).is_empty());
    }
    assert_eq!(
        ROWS.map(PauseItem::label),
        ["Volume", "Screen shake", "Fullscreen", "Reduce flashing"]
    );
    assert_eq!(
        ROWS.map(PauseItem::slider),
        [Some(Slider::Volume), Some(Slider::ScreenShake), None, None]
    );
}

#[test]
fn down_and_up_pass_through_the_rows_in_the_order_they_are_drawn() {
    let mut menu = settings_menu();
    assert_eq!(menu.selected_item(), Some(PauseItem::Back));
    for expected in ROWS {
        menu.step(1);
        assert_eq!(menu.selected_item(), Some(expected));
    }
    menu.step(1);
    assert_eq!(
        menu.selected_item(),
        Some(PauseItem::Bind(Action::MoveLeft))
    );
    menu.step(-5);
    assert_eq!(menu.selected_item(), Some(PauseItem::Back));
}

#[test]
fn enter_switches_fullscreen_and_only_selects_a_slider() {
    for (item, outcome) in [
        (PauseItem::Volume, PauseOutcome::Continue),
        (PauseItem::ScreenShake, PauseOutcome::Continue),
        (PauseItem::Fullscreen, PauseOutcome::ToggleFullscreen),
        (
            PauseItem::ReduceFlashing,
            PauseOutcome::ToggleReduceFlashing,
        ),
    ] {
        let mut menu = settings_menu();
        menu.select(item);
        assert_eq!(menu.activate_selected(), outcome);
        assert_eq!(menu.screen(), Some(PauseScreen::Settings));
        assert_eq!(menu.selected_item(), Some(item));
    }
    // The rows are not there on the other screens, or while the menu is closed.
    let mut main = PauseMenu::default();
    assert_eq!(main.activate(PauseItem::Fullscreen), PauseOutcome::Continue);
    main.escape();
    assert_eq!(main.activate(PauseItem::Fullscreen), PauseOutcome::Continue);
}

#[test]
fn the_rows_are_stacked_above_the_keybinds_inside_a_panel_that_fits_the_screen() {
    let panel = panel_rect(PauseScreen::Settings, VIEW);
    assert!(panel.y >= 0.0 && panel.bottom() <= VIEW.y);
    let rows = rects();
    assert_eq!(rows.iter().map(|(item, _)| *item).collect::<Vec<_>>(), ROWS);
    let first_bind = button_rects(PauseScreen::Settings, VIEW)[0].1;
    assert!(panel.y + title_baseline() < rows[0].1.y);
    for pair in rows.windows(2) {
        assert!(pair[0].1.bottom() < pair[1].1.y);
    }
    assert!(rows[2].1.bottom() < first_bind.y);
    for (item, row) in rows {
        assert_eq!((row.x, row.w), (first_bind.x, first_bind.w));
        let center = row.center();
        assert_eq!(setting_at(PauseScreen::Settings, VIEW, center), Some(item));
        assert_eq!(item_at(PauseScreen::Settings, VIEW, center), None);
        let value = value_rect(row);
        let [primary, alternate] = slot_rects(row);
        assert_eq!((value.x, value.right()), (primary.x, alternate.right()));
        // A value row is not a key button.
        assert_eq!(slot_at(PauseScreen::Settings, VIEW, value.center()), None);
    }
}

#[test]
fn a_slider_track_is_found_under_the_mouse_and_nothing_else_is() {
    for (item, row) in rects() {
        let track = value_rect(row);
        assert_eq!(
            slider_at(PauseScreen::Settings, VIEW, track.center()),
            item.slider()
        );
        let label = Vec2::new(row.x + 5.0, row.center().y);
        assert_eq!(slider_at(PauseScreen::Settings, VIEW, label), None);
        assert_eq!(slider_at(PauseScreen::Main, VIEW, track.center()), None);
    }
    assert_eq!(slider_at(PauseScreen::Settings, VIEW, Vec2::ZERO), None);
    assert_eq!(setting_at(PauseScreen::Settings, VIEW, Vec2::ZERO), None);
}

#[test]
fn the_mouse_position_becomes_a_step_of_5_and_stops_at_both_ends() {
    let track = Rect::new(100.0, 0.0, 200.0, 26.0);
    for (x, percent) in [
        (100.0, 0),
        (200.0, 50),
        (300.0, 100),
        (104.0, 0),
        (106.0, 5),
        (247.0, 75),
        (-1000.0, 0),
        (1000.0, 100),
    ] {
        assert_eq!(slider_percent(track, x), percent, "at {x}");
    }
}

#[test]
fn grabbing_selects_the_row_ends_a_wait_and_is_dropped_on_leaving() {
    let mut menu = settings_menu();
    menu.activate_slot(Action::Jump, Slot::Primary);
    menu.grab_slider(Slider::ScreenShake);
    assert_eq!(menu.listening(), None);
    assert_eq!(menu.selected_item(), Some(PauseItem::ScreenShake));
    assert_eq!(menu.dragging(), Some(Slider::ScreenShake));
    menu.release_slider();
    assert_eq!(menu.dragging(), None);
    menu.grab_slider(Slider::Volume);
    menu.escape();
    assert_eq!(menu.dragging(), None);
    // Nothing to grab off the Settings screen.
    menu.grab_slider(Slider::Volume);
    assert_eq!(menu.dragging(), None);
    assert_eq!(menu.selected_item(), Some(PauseItem::Settings));
}
