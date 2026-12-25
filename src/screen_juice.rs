//! Draws the full-screen effects of `hollow_steps::juice`, under the HUD, in virtual-screen
//! coordinates.

use macroquad::prelude::*;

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
