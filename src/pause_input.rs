//! Macroquad adapter for the pause menu: this frame's keys and mouse in, `GameState` calls out.
//! The rules (what each button does, where the buttons are) live in `hollow_steps::pause_menu`.

use hollow_steps::camera::Letterbox;
use hollow_steps::game::GameState;
use hollow_steps::keybinds;
use hollow_steps::pause_menu::{item_at, setting_at, slot_at, PauseOutcome};
use macroquad::prelude::*;

/// Feeds this frame's input to the pause menu when it is open: Up/Down (or W/S) move the
/// selection, Left/Right (or A/D) move a slider or pick the primary or alternate key of a
/// keybind row, Enter presses the selection, the mouse selects a button by resting on it,
/// presses it by clicking and drags a slider by its track. While a keybind row waits for a key, the next bindable key pressed becomes the
/// binding (Delete or Backspace empty an alternate key) and the menu's own keys do nothing.
/// Escape is not handled here (`GameState::press_escape`). `keyboard` is false while a text box
/// of another window has the keys. Returns `Exit` when Exit was pressed.
pub fn handle(game: &mut GameState, view: Vec2, keyboard: bool) -> PauseOutcome {
    let Some(screen) = game.pause_menu().screen() else {
        return PauseOutcome::Continue;
    };
    if game.pause_menu().listening().is_some() {
        if keyboard {
            if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
                game.pause_clear_key();
            } else if let Some(key) = keybinds::first_pressed(is_key_pressed) {
                game.pause_bind_key(key);
            }
        }
    } else if keyboard {
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            game.pause_step(-1);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            game.pause_step(1);
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            game.pause_step_slot(-1);
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            game.pause_step_slot(1);
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            return game.pause_activate_selected();
        }
    }
    // The same fit the frame is drawn with, so the mouse lands on what is on screen.
    let letterbox = Letterbox::fit(vec2(screen_width(), screen_height()), view);
    let mouse = letterbox.window_to_virtual(Vec2::from(mouse_position()));
    // A slider that has the mouse keeps it, so dragging across other rows does not select them.
    let pressed = is_mouse_button_pressed(MouseButton::Left);
    let held = is_mouse_button_down(MouseButton::Left);
    if game.pause_slider_pointer(view, mouse, pressed, held) {
        return PauseOutcome::Continue;
    }
    // A key button of a keybind row is its own target; the rest of the row presses the row.
    if let Some((action, slot)) = slot_at(screen, view, mouse) {
        if mouse_delta_position() != Vec2::ZERO {
            game.pause_hover_slot(action, slot);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            return game.pause_activate_slot(action, slot);
        }
        return PauseOutcome::Continue;
    }
    let hovered = setting_at(screen, view, mouse).or_else(|| item_at(screen, view, mouse));
    if let Some(item) = hovered {
        // Only a moving mouse selects, so a mouse left resting on a button does not undo
        // the keyboard's choice.
        if mouse_delta_position() != Vec2::ZERO {
            game.pause_hover(item);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            return game.pause_activate(item);
        }
    }
    PauseOutcome::Continue
}
