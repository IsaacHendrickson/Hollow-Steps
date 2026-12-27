//! Macroquad drawing of the hub's shop in the world: a stall and its keeper, from the `shop`
//! sheet, where `run.ron` puts it, and the "Up: shop" prompt while the player stands in reach.
//! The prompt follows the rule that opens the shop (`GameState::shop_in_reach`), so the two
//! cannot disagree. Called from `scene.rs`.

use hollow_steps::game::GameState;
use hollow_steps::shop_menu::SHOP_SIZE;
use hollow_steps::sprite::ART_PIXEL;
use macroquad::prelude::*;

use crate::scene_pickups::reach_marks;
use crate::sprite_draw::{Sprites, Stand};
use crate::ui_draw;

const PROMPT: &str = "Up: shop";
const PROMPT_SIZE: u16 = 20;

/// Draws the stall and, in reach, its prompt. Draws nothing where there is no shop to use (in a
/// run, on the result screen, in a test room, in any room but the hub). `clock` (seconds) moves
/// the keeper and the lantern.
pub fn draw_shop(game: &GameState, sprites: &Sprites, clock: f32) {
    let Some(position) = game.shop_position() else {
        return;
    };
    let feet = position + vec2(0.0, SHOP_SIZE.y / 2.0);
    let sheet = sprites.get("shop");
    let clip = sheet.and_then(|sheet| sheet.meta.animations.get("idle"));
    if let (Some(sheet), Some(clip)) = (sheet, clip) {
        let at = Stand {
            feet,
            facing_left: false,
            scale: 1.0,
        };
        sheet.draw(clip, clip.frame_at(clock), at, WHITE);
    }
    if !game.shop_in_reach() {
        return;
    }
    let top = feet.y - 32.0 * ART_PIXEL;
    reach_marks(vec2(feet.x, top + 32.0), vec2(64.0, 64.0));
    let text_width = ui_draw::measure(PROMPT, f32::from(PROMPT_SIZE)).width;
    ui_draw::text(
        PROMPT,
        position.x - text_width / 2.0,
        top - 14.0,
        f32::from(PROMPT_SIZE),
        WHITE,
    );
}
