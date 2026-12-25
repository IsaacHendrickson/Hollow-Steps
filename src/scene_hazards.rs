//! Macroquad drawing of a room's hazards in play, from the `spikes`, `thorns` and `lava` sheets:
//! dark points tipped in the hazard's color, which is the danger color unless its author picked
//! one. The room editor's canvas still draws `hollow_steps::hazard_look`'s plain shapes.

use hollow_steps::hazard::Hazard;
use hollow_steps::hazard_look::{HazardFacing, HazardStyle};
use hollow_steps::sprite::ART_PIXEL;
use hollow_steps::terrain_style::Rgb;
use macroquad::prelude::*;

use crate::scene_tiles::{fill, paint, Draw, Tile};
use crate::sprite_draw::Sprites;

/// The color of everything that hurts (docs/art-direction.md).
pub const DANGER: Rgb = (1.0, 0.31, 0.43);
/// Lava under its surface: this much of its color, the rest black.
const DEEP: f32 = 0.45;
/// Seconds each of the lava's four frames shows.
const LAVA_FRAME: f32 = 0.16;

/// The art pixels of each style from its points back to its base.
fn depth(style: HazardStyle) -> f32 {
    match style {
        HazardStyle::Spikes => 8.0,
        HazardStyle::Thorns => 10.0,
        HazardStyle::Lava => 6.0,
    }
}

fn draws(rect: Rect, style: HazardStyle, facing: HazardFacing, color: Rgb, time: f32) -> Vec<Draw> {
    let (way, tinted) = match facing {
        HazardFacing::Up => ("up", "up_tint"),
        HazardFacing::Down => ("down", "down_tint"),
        HazardFacing::Left => ("left", "left_tint"),
        HazardFacing::Right => ("right", "right_tint"),
    };
    let sheet = match style {
        HazardStyle::Spikes => "spikes",
        HazardStyle::Thorns => "thorns",
        HazardStyle::Lava => "lava",
    };
    let deep = depth(style);
    let sideways = matches!(facing, HazardFacing::Left | HazardFacing::Right);
    let (width, height) = if sideways { (deep, 16.0) } else { (16.0, deep) };
    // Laid from the pointed edge, so the points are always whole.
    let (from_right, from_bottom) = (facing == HazardFacing::Right, facing == HazardFacing::Down);
    let mut list = Vec::new();
    let mut area = rect;
    let mut frame = 0;
    if style == HazardStyle::Lava {
        frame = (time.max(0.0) / LAVA_FRAME) as usize % 4;
        let dark = (color.0 * DEEP, color.1 * DEEP, color.2 * DEEP);
        list.push(fill(rect, dark, 1.0));
        // Only the surface is tiled; the body is the fill.
        let surface = deep * ART_PIXEL;
        match facing {
            HazardFacing::Up => area.h = surface.min(rect.h),
            HazardFacing::Down => {
                area.h = surface.min(rect.h);
                area.y = rect.bottom() - area.h;
            }
            HazardFacing::Left => area.w = surface.min(rect.w),
            HazardFacing::Right => {
                area.w = surface.min(rect.w);
                area.x = rect.right() - area.w;
            }
        }
    }
    for (clip, tint) in [(tinted, color), (way, (1.0, 1.0, 1.0))] {
        let tile = Tile::new(sheet, clip, width, height)
            .frame(frame)
            .tint(tint);
        list.extend(tile.over(area, from_right, from_bottom));
    }
    list
}

/// Draws every hazard of the room; call with the world camera set. `view` is the world
/// rectangle the camera shows and `time` is seconds (only lava moves with it).
pub fn draw_hazards(hazards: &[Hazard], sprites: &Sprites, view: Rect, time: f32) {
    for hazard in hazards {
        let color = hazard.color.unwrap_or(DANGER);
        let list = draws(hazard.rect, hazard.style, hazard.facing, color, time);
        paint(&list, sprites, view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_and_facing_draws_inside_the_hit_rectangle() {
        let rect = Rect::new(40.0, 60.0, 72.0, 20.0);
        for style in HazardStyle::ALL {
            for facing in HazardFacing::ALL {
                let list = draws(rect, style, facing, DANGER, 0.3);
                assert!(!list.is_empty(), "{style:?} {facing:?}");
                for draw in list {
                    let (Draw::Piece { dest, .. } | Draw::Fill { dest, .. }) = draw;
                    assert!(dest.x >= rect.x && dest.right() <= rect.right() + 0.01);
                    assert!(dest.y >= rect.y && dest.bottom() <= rect.bottom() + 0.01);
                }
            }
        }
    }
}
