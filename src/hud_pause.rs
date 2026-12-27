//! Drawing of the pause menu and its Settings screen. The layout comes from
//! `hollow_steps::pause_menu`, which the mouse hit-testing uses too.

use hollow_steps::keybinds::{key_label, Action, Keybinds, Slot};
use hollow_steps::pause_menu::{
    button_rects, panel_rect, seed_origin, setting_rects, slot_rects, status_rect, title_baseline,
    value_rect, PauseItem, PauseMenu, PauseScreen, SEED_FONT_SIZE,
};
use hollow_steps::settings::{Settings, MAX_PERCENT};
use macroquad::prelude::*;

use crate::hud::{centered_baseline, draw_text_centered};
use crate::ui_draw;

/// The pause menu over the frozen picture: a dim veil, the panel, its title and the buttons of
/// the open screen with the selected one lit. Draws nothing while the menu is closed. The
/// layout comes from `pause_menu`, which the mouse hit-testing uses too. `seed` is the run's
/// seed line (`GameState::pause_seed_label`), drawn small in the corner on every screen.
pub fn draw_pause_menu(
    menu: &PauseMenu,
    binds: &Keybinds,
    settings: &Settings,
    seed: Option<&str>,
    view: Vec2,
) {
    let Some(screen) = menu.screen() else { return };
    draw_rectangle(0.0, 0.0, view.x, view.y, Color::from_rgba(0, 0, 0, 180));
    let panel = panel_rect(screen, view);
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        Color::from_rgba(28, 32, 50, 255),
    );
    draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, 2.0, GRAY);
    let title = screen.title();
    let title_size = ui_draw::measure(title, 36.0);
    ui_draw::text(
        title,
        panel.center().x - title_size.width / 2.0,
        panel.y + title_baseline(),
        36.0,
        WHITE,
    );
    // The Settings screen lists many rows, so its text is smaller.
    let font_size = match screen {
        PauseScreen::Main | PauseScreen::RunMain | PauseScreen::Confirm => 28,
        PauseScreen::Settings => 20,
    };
    for (item, rect) in setting_rects(screen, view) {
        let selected = menu.selected_item() == Some(item);
        draw_setting_row(settings, item, rect, selected, font_size);
    }
    for (item, rect) in button_rects(screen, view) {
        let selected = menu.selected_item() == Some(item);
        match item {
            PauseItem::Bind(action) => {
                draw_bind_row(menu, binds, action, rect, selected, font_size);
            }
            _ => {
                draw_pause_button(rect, selected);
                draw_text_centered(item.label(), rect, font_size, WHITE);
            }
        }
    }
    if screen == PauseScreen::Settings {
        draw_settings_status(menu, view);
    }
    if let Some(label) = seed {
        draw_pause_seed(label, view);
    }
}

/// The seed line in the corner of the paused screen, in the dim colour of the result screen's.
fn draw_pause_seed(label: &str, view: Vec2) {
    let width = ui_draw::measure(label, f32::from(SEED_FONT_SIZE)).width;
    let size = Vec2::new(width, f32::from(SEED_FONT_SIZE));
    let origin = seed_origin(view, size);
    let rect = Rect::new(origin.x, origin.y, size.x, size.y);
    ui_draw::text(
        label,
        rect.x,
        centered_baseline(rect.center().y, SEED_FONT_SIZE),
        f32::from(SEED_FONT_SIZE),
        LIGHTGRAY,
    );
}

pub(crate) fn draw_pause_button(rect: Rect, selected: bool) {
    let (fill, border) = if selected {
        (Color::from_rgba(70, 78, 120, 255), GOLD)
    } else {
        (Color::from_rgba(44, 50, 78, 255), GRAY)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, border);
}

/// One keybind row: the action's name on the left and its primary and alternate key buttons on
/// the right. The highlighted key button of the selected row is gold; the one waiting for a key
/// is orange and says so.
fn draw_bind_row(
    menu: &PauseMenu,
    binds: &Keybinds,
    action: Action,
    row: Rect,
    selected: bool,
    font_size: u16,
) {
    let label_color = if selected { GOLD } else { WHITE };
    ui_draw::text(
        action.label(),
        row.x + 8.0,
        centered_baseline(row.center().y, font_size),
        f32::from(font_size),
        label_color,
    );
    for slot in Slot::ALL {
        let rect = slot_rects(row)[slot.index()];
        let waiting = menu.listening() == Some((action, slot));
        if waiting {
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::from_rgba(96, 62, 40, 255),
            );
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, ORANGE);
            draw_text_centered("Press a key", rect, font_size, WHITE);
        } else {
            draw_pause_button(rect, selected && menu.slot() == slot);
            let key = binds.key(action, slot);
            let color = if key.is_some() { WHITE } else { GRAY };
            draw_text_centered(key_label(key), rect, font_size, color);
        }
    }
}

/// One value row of the Settings screen: its name on the left and, on the right, a slider's
/// filled track with its percent, or the Fullscreen button.
fn draw_setting_row(
    settings: &Settings,
    item: PauseItem,
    row: Rect,
    selected: bool,
    font_size: u16,
) {
    ui_draw::text(
        item.label(),
        row.x + 8.0,
        centered_baseline(row.center().y, font_size),
        f32::from(font_size),
        if selected { GOLD } else { WHITE },
    );
    let value = value_rect(row);
    draw_pause_button(value, selected);
    let text = match item.slider() {
        Some(slider) => {
            let percent = settings.percent(slider);
            let filled = value.w * percent as f32 / MAX_PERCENT as f32;
            draw_rectangle(
                value.x,
                value.y,
                filled,
                value.h,
                Color::from_rgba(120, 104, 48, 255),
            );
            let border = if selected { GOLD } else { GRAY };
            draw_rectangle_lines(value.x, value.y, value.w, value.h, 2.0, border);
            format!("{percent}%")
        }
        None => {
            let on = match item {
                PauseItem::ReduceFlashing => settings.reduce_flashing,
                _ => settings.fullscreen,
            };
            if on { "On" } else { "Off" }.to_owned()
        }
    };
    draw_text_centered(&text, value, font_size, WHITE);
}

/// The Settings screen's message line: the message if there is one, else what to do next.
fn draw_settings_status(menu: &PauseMenu, view: Vec2) {
    let area = status_rect(view);
    let (text, color) = match (menu.note(), menu.listening()) {
        (Some(note), _) => (note.to_owned(), Color::from_rgba(240, 200, 120, 255)),
        (None, Some((action, slot))) => {
            let clear = if slot == Slot::Alternate {
                ", Delete clears"
            } else {
                ""
            };
            (
                format!("{}: press a key. Esc cancels{clear}.", action.label()),
                WHITE,
            )
        }
        (None, None) => {
            let hint = match menu.selected_item() {
                Some(item) if item.slider().is_some() => "Left/Right or drag to change.",
                Some(PauseItem::Fullscreen | PauseItem::ReduceFlashing) => {
                    "Enter or click to switch."
                }
                _ => "Enter or click to rebind a key. Left/Right switch keys.",
            };
            (hint.to_owned(), LIGHTGRAY)
        }
    };
    let text = fit_text(&text, area.w, 18);
    ui_draw::text(
        &text,
        area.x,
        centered_baseline(area.center().y, 18),
        18.0,
        color,
    );
}

/// `text` cut short with "..." so it is no wider than `max_width` at `font_size`.
fn fit_text(text: &str, max_width: f32, font_size: u16) -> String {
    let fits =
        |candidate: &str| ui_draw::measure(candidate, f32::from(font_size)).width <= max_width;
    if fits(text) {
        return text.to_owned();
    }
    let mut shortened = text.to_owned();
    while shortened.pop().is_some() {
        let candidate = format!("{}...", shortened.trim_end());
        if fits(&candidate) {
            return candidate;
        }
    }
    "...".to_owned()
}
