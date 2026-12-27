//! Draws the full-screen effects of `hollow_steps::juice` in virtual-screen coordinates.

use hollow_steps::juice::Moment;
use macroquad::prelude::*;

use crate::sprite_draw::snap;
use crate::ui_draw;

/// Width of one step of the edge, and how many steps reach inward.
const STEP: f32 = 8.0;
const STEPS: u32 = 6;

/// A band of `color` around the screen, strongest at the border, in pixel steps.
pub fn edge(view: Vec2, color: (f32, f32, f32), alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    for step in 0..STEPS {
        let strength = 1.0 - step as f32 / STEPS as f32;
        let shade = Color::new(color.0, color.1, color.2, alpha * strength * strength);
        let at = step as f32 * STEP;
        let (w, h) = (view.x - at * 2.0, view.y - at * 2.0);
        draw_rectangle(at, at, w, STEP, shade);
        draw_rectangle(at, view.y - at - STEP, w, STEP, shade);
        draw_rectangle(at, at + STEP, STEP, h - STEP * 2.0, shade);
        draw_rectangle(view.x - at - STEP, at + STEP, STEP, h - STEP * 2.0, shade);
    }
}

/// Black over the whole view, for the fade into a room.
pub fn cover(view: Vec2, alpha: f32) {
    if alpha > 0.0 {
        draw_rectangle(
            0.0,
            0.0,
            view.x,
            view.y,
            Color::new(0.02, 0.02, 0.05, alpha),
        );
    }
}

fn centered(text: &str, view: Vec2, y: f32, size: f32, color: Color) {
    let width = ui_draw::measure(text, size).width;
    ui_draw::text(text, (view.x - width) / 2.0, y, size, color);
}

/// The boss's name on a dark band a third of the way down.
pub fn card(view: Vec2, text: &str, alpha: f32) {
    let y = view.y * 0.3;
    draw_rectangle(
        0.0,
        y - 40.0,
        view.x,
        58.0,
        Color::new(0.03, 0.02, 0.06, 0.7 * alpha),
    );
    draw_rectangle(
        view.x * 0.25,
        y + 16.0,
        view.x * 0.5,
        2.0,
        Color::new(1.0, 0.31, 0.427, alpha),
    );
    centered(text, view, y, 48.0, Color::new(1.0, 1.0, 1.0, alpha));
}

/// The player breaking apart, or the last boss: the world dims, pixels fly out from `at` (a
/// screen position) and the outcome is named. `flash` false leaves out the opening flash.
pub fn moment(view: Vec2, moment: &Moment, at: Vec2, flash: bool) {
    let progress = moment.progress();
    let color = if moment.won {
        Color::new(1.0, 0.83, 0.36, 1.0)
    } else {
        Color::new(0.27, 0.88, 0.85, 1.0)
    };
    cover(view, 0.6 * progress);
    if flash && progress < 0.15 {
        let alpha = 0.5 * (1.0 - progress / 0.15);
        draw_rectangle(0.0, 0.0, view.x, view.y, Color::new(1.0, 0.95, 0.9, alpha));
    }
    let spread = 1.0 - (1.0 - progress) * (1.0 - progress);
    let count = if moment.won { 64 } else { 32 };
    for index in 0..count {
        let seed = index as f32 * 0.618_034;
        let angle = seed.fract() * std::f32::consts::TAU;
        let reach = 40.0 + (seed * 7.0).fract() * if moment.won { 220.0 } else { 110.0 };
        let fall = if moment.won { -60.0 } else { 90.0 };
        let place =
            at + Vec2::from_angle(angle) * reach * spread + vec2(0.0, fall * progress * progress);
        let size = if index % 3 == 0 { 6.0 } else { 4.0 };
        let shade = Color::new(color.r, color.g, color.b, 1.0 - progress * 0.6);
        draw_rectangle(snap(place.x), snap(place.y), size, size, shade);
    }
    let title = if moment.won { "Victory" } else { "You fell" };
    let alpha = ((progress - 0.3) / 0.4).clamp(0.0, 1.0);
    centered(
        title,
        view,
        view.y * 0.3,
        56.0,
        Color::new(color.r, color.g, color.b, alpha),
    );
}
