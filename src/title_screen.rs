//! Macroquad adapter for the title screen: this frame's keys and mouse in, `GameState` calls
//! out, and the drawing. The rules (what each button does, where the buttons are) live in
//! `hollow_steps::title_menu` and `GameState`.

use hollow_steps::camera::Letterbox;
use hollow_steps::game::{GameState, TitleOutcome};
use hollow_steps::title_menu::{button_rects, item_at, title_origin};
use macroquad::prelude::*;

use crate::hud::draw_text_centered;
use crate::pause_input;
use crate::ui_draw;

const BUTTON_FONT: u16 = 28;

/// Feeds this frame's input to the title screen: Up/Down (or W/S) and Enter, or the mouse. With
/// its Settings screen open the input goes there instead, as in the pause menu. `keyboard` is
/// false while a text box of another window has the keys. Returns `Quit` when Quit was pressed.
pub fn handle(game: &mut GameState, view: Vec2, keyboard: bool) -> TitleOutcome {
    if game.pause_menu().is_open() {
        if keyboard && is_key_pressed(KeyCode::Escape) {
            game.press_escape();
        } else {
            // There is no Exit on the Settings screen, so nothing is left for the caller.
            pause_input::handle(game, view, keyboard);
        }
        return TitleOutcome::Continue;
    }
    if keyboard {
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            game.title_step(-1);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            game.title_step(1);
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            return game.title_activate_selected();
        }
    }
    // The same fit the frame is drawn with, so the mouse lands on what is on screen.
    let letterbox = Letterbox::fit(vec2(screen_width(), screen_height()), view);
    let mouse = letterbox.window_to_virtual(Vec2::from(mouse_position()));
    if let Some(item) = item_at(view, mouse) {
        // Only a moving mouse selects, as in the pause menu.
        if mouse_delta_position() != Vec2::ZERO {
            game.title_hover(item);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            return game.title_activate(item);
        }
    }
    TitleOutcome::Continue
}

/// The logo and the buttons over `title_scene`'s moving cave. With Settings open the scene is
/// veiled and; the pause menu's drawing puts the screen on it.
/// Draws nothing while the title is closed.
pub fn draw(game: &GameState, view: Vec2) {
    if !game.title_open() {
        return;
    }
    if game.pause_menu().is_open() {
        draw_rectangle(0.0, 0.0, view.x, view.y, Color::from_rgba(10, 8, 18, 180));
        return;
    }
    ui_draw::logo(|size| title_origin(view, size));
    for (item, rect) in button_rects(view) {
        ui_draw::button(rect, game.title_menu().selected_item() == item);
        draw_text_centered(item.label(), rect, BUTTON_FONT, WHITE);
    }
}
