//! Macroquad drawing of the health bar over an enemy: a near-black case with a lit edge and the
//! health left in the danger color, on the art-pixel grid.

use hollow_steps::enemy::Enemy;
use hollow_steps::sprite::ART_PIXEL;
use macroquad::prelude::*;

use crate::sprite_draw::snap;

const CASE: Color = Color::new(0.03, 0.02, 0.06, 1.0);
const EDGE: Color = Color::new(0.43, 0.42, 0.53, 1.0);
const LOST: Color = Color::new(0.29, 0.10, 0.16, 1.0);
const LEFT: Color = Color::new(1.0, 0.31, 0.43, 1.0);
/// The bar's height, its case included.
const HEIGHT: f32 = 5.0 * ART_PIXEL;

/// How much of `width` the health left fills: whole art pixels, and at least one while alive.
fn filled(width: f32, health: u16, max: u16) -> f32 {
    if health == 0 || max == 0 {
        return 0.0;
    }
    snap(width * f32::from(health) / f32::from(max)).clamp(ART_PIXEL.min(width), width)
}

/// The bar above the drawn picture, whose top is `top`.
pub fn draw(enemy: &Enemy, top: f32) {
    let width = snap(enemy.visual_size().x);
    let left = snap(enemy.visual_center().x - width / 2.0);
    let y = snap(top) - HEIGHT - ART_PIXEL;
    let inner = width - 2.0 * ART_PIXEL;
    draw_rectangle(left, y, width, HEIGHT, CASE);
    draw_rectangle(left + ART_PIXEL, y, inner, ART_PIXEL, EDGE);
    let bar = vec2(left + ART_PIXEL, y + 2.0 * ART_PIXEL);
    draw_rectangle(bar.x, bar.y, inner, 2.0 * ART_PIXEL, LOST);
    let health = filled(inner, enemy.health(), enemy.max_health());
    draw_rectangle(bar.x, bar.y, health, 2.0 * ART_PIXEL, LEFT);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fill_follows_the_health_and_never_hides_a_living_enemy() {
        assert_eq!(filled(40.0, 10, 10), 40.0);
        assert_eq!(filled(40.0, 5, 10), 20.0);
        assert_eq!(filled(40.0, 1, 1000), ART_PIXEL);
        assert_eq!(filled(40.0, 0, 10), 0.0);
        assert_eq!(filled(40.0, 1, 0), 0.0);
    }
}
