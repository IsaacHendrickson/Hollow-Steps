//! Macroquad drawing of the notice (`hollow_steps::notice`): a short message such as
//! "Locked: needs Key 3", at the top center of the virtual screen, only while it is showing.
use hollow_steps::camera::{anchored, Anchor};
use hollow_steps::game::GameState;
use macroquad::prelude::*;

use crate::hud::centered_baseline;
use crate::ui_draw;

const FONT_SIZE: u16 = 26;
const PADDING: Vec2 = Vec2::new(18.0, 10.0);
/// How far below the top edge the notice hangs, clear of the room title at the right.
const TOP_OFFSET: f32 = 92.0;
const WARNING: Color = Color::new(0.94, 0.78, 0.47, 1.0);

pub fn draw_notice(game: &GameState, view: Vec2) {
    let Some(text) = game.notice() else {
        return;
    };
    // Below the boss's bar and cue in a boss room.
    let below_boss = if game.room().boss_special.is_some() {
        46.0
    } else {
        0.0
    };
    let top = TOP_OFFSET + below_boss;
    let width = ui_draw::measure(text, f32::from(FONT_SIZE)).width;
    let panel = vec2(width, f32::from(FONT_SIZE)) + PADDING * 2.0;
    let at = anchored(view, Anchor::TopCenter, panel, vec2(0.0, top));
    draw_rectangle(
        at.x,
        at.y,
        panel.x,
        panel.y,
        Color::from_rgba(22, 24, 40, 230),
    );
    draw_rectangle_lines(at.x, at.y, panel.x, panel.y, 2.0, WARNING);
    ui_draw::text(
        text,
        at.x + PADDING.x,
        centered_baseline(at.y + panel.y / 2.0, FONT_SIZE),
        f32::from(FONT_SIZE),
        WARNING,
    );
}
