//! Macroquad drawing of the health and mana bars from the rectangles `hud_bars::layout_bars`
//! returns, and of the frame every HUD bar sits in. All the rules (where the base part, the
//! added capacity, the locked end and the divider go) are in `hollow_steps::hud_bars`.

use hollow_steps::hud_bars::{BarColors, BarLayout, Rgba};
use macroquad::prelude::*;

use crate::sprite_draw::snap;

const OUTLINE: Color = Color::new(0.027, 0.024, 0.06, 1.0);
const LIT_EDGE: Color = Color::new(0.45, 0.50, 0.72, 1.0);
const SHADE_EDGE: Color = Color::new(0.20, 0.22, 0.36, 1.0);
/// One art pixel.
const P: f32 = 2.0;

fn color([red, green, blue, alpha]: Rgba) -> Color {
    Color::from_rgba(red, green, blue, alpha)
}

/// A filled part with a lighter top row and a darker bottom row; a part with nothing in it
/// (zero width) draws nothing.
fn fill(rect: Rect, rgba: Rgba) {
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    let x = snap(rect.x);
    let width = snap(rect.right()) - x;
    draw_rectangle(x, rect.y, width, rect.h, color(rgba));
    if rect.h >= 4.0 * P {
        draw_rectangle(x, rect.y, width, P, Color::new(1.0, 1.0, 1.0, 0.35));
        draw_rectangle(
            x,
            rect.bottom() - P,
            width,
            P,
            Color::new(0.0, 0.0, 0.0, 0.35),
        );
    }
}

/// The socket around a bar: a dark outline, a lit top, shaded sides and a stud past each end.
pub fn frame(bar: Rect) {
    let (x, y, w, h) = (snap(bar.x), snap(bar.y), snap(bar.w), snap(bar.h));
    draw_rectangle(x - 2.0 * P, y - P, w + 4.0 * P, h + 2.0 * P, OUTLINE);
    draw_rectangle(x - P, y - 2.0 * P, w + 2.0 * P, h + 4.0 * P, OUTLINE);
    draw_rectangle(x, y - P, w, P, LIT_EDGE);
    draw_rectangle(x, y + h, w, P, SHADE_EDGE);
    draw_rectangle(x - P, y, P, h, SHADE_EDGE);
    draw_rectangle(x + w, y, P, h, SHADE_EDGE);
    for end in [x - 2.0 * P, x + w + P] {
        draw_rectangle(end, y + h / 2.0 - P, P, 2.0 * P, LIT_EDGE);
    }
}

/// The bars, back to front: the empty health bar (the added capacity has the same empty and
/// fill colors, so it is part of it), the trailing bar, the pending heal and the current health,
/// then the greyed locked end and the divider at the start of added capacity; then the same for
/// the mana bar. The trail of a hit ends in a bright edge.
pub fn draw_bars(layout: &BarLayout, colors: &BarColors) {
    frame(layout.empty);
    fill(layout.empty, colors.empty);
    fill(layout.trailing, colors.trailing);
    if layout.trailing.right() > layout.health.right() + P {
        let edge = snap(layout.trailing.right()) - P;
        draw_rectangle(edge, layout.trailing.y, P, layout.trailing.h, WHITE);
    }
    fill(layout.pending, colors.pending);
    fill(layout.health, colors.health);
    fill(layout.health_locked, colors.locked);
    fill(layout.health_edge, colors.extension_edge);
    frame(layout.mana_empty);
    fill(layout.mana_empty, colors.mana_empty);
    fill(layout.mana, colors.mana);
    fill(layout.mana_locked, colors.locked);
    fill(layout.mana_edge, colors.extension_edge);
}
