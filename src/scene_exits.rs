//! Macroquad drawing of the ways out of a room: doors and edge exits, glowing in the room's
//! lit-line color while they can be used and shut with black bars while they cannot (the boss
//! lives, or a key is needed), with a padlock and the key's number for a key, and the "Up:
//! enter" prompt. Everything stays inside the exit's zone, the area that acts.

use hollow_steps::exit_lock::{label_rect, lock_label};
use hollow_steps::room::{Exit, RoomEdge};
use hollow_steps::sprite::ART_PIXEL;
use hollow_steps::terrain_style::Rgb;
use macroquad::prelude::*;

use crate::scene_tiles::{fill, paint, Draw, Tile};
use crate::sprite_draw::{snap, Sprites};
use crate::ui_draw;

const STONE: Rgb = (0.23, 0.22, 0.32);
const RIM: Rgb = (0.43, 0.42, 0.53);
const HOLLOW: Rgb = (0.03, 0.02, 0.06);
const USABLE: Rgb = (1.0, 0.91, 0.69);
const BAR_LIGHT: Rgb = (0.55, 0.55, 0.68);
const LABEL_SIZE: u16 = 20;
const LABEL_COLOR: Color = Color::new(1.0, 0.91, 0.69, 1.0);

/// Width of a door's jambs and height of its lintel.
const JAMB: f32 = 3.0 * ART_PIXEL;

/// The black bars over `area`.
fn bars(area: Rect) -> Vec<Draw> {
    let mut list = vec![fill(area, HOLLOW, 0.35)];
    list.extend(Tile::new("grate", "idle", 8.0, 8.0).over(area, false, false));
    list
}

/// A small padlock in the middle of `zone`, no bigger than it.
fn padlock(zone: Rect) -> Vec<Draw> {
    let c = vec2(snap(zone.center().x), snap(zone.center().y));
    let part = |x: f32, y: f32, w: f32, h: f32, color| {
        let at = Rect::new(c.x + x * ART_PIXEL, c.y + y * ART_PIXEL, w * 2.0, h * 2.0);
        at.intersect(zone).map(|at| fill(at, color, 1.0))
    };
    [
        part(-3.0, -6.0, 6.0, 2.0, BAR_LIGHT),
        part(-3.0, -4.0, 2.0, 4.0, BAR_LIGHT),
        part(1.0, -4.0, 2.0, 4.0, BAR_LIGHT),
        part(-5.0, -1.0, 10.0, 8.0, USABLE),
        part(-1.0, 1.0, 2.0, 4.0, HOLLOW),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// A doorway filling `zone`: stone jambs under a stepped arch, light behind it in `glow`, and a
/// pale keystone that marks it as something to use. Shut, the light dims behind bars.
pub(crate) fn door_draws(zone: Rect, glow: Rgb, shut: bool) -> Vec<Draw> {
    let jamb = JAMB.min(zone.w / 4.0);
    let top = JAMB.min(zone.h / 4.0);
    let opening = Rect::new(
        zone.x + jamb,
        zone.y + top,
        zone.w - 2.0 * jamb,
        zone.h - top,
    );
    let mut list = vec![fill(zone, STONE, 1.0), fill(opening, HOLLOW, 1.0)];
    let strength = if shut { 0.35 } else { 1.0 };
    for (inset, rise, alpha) in [(0.0, 0.0, 0.22), (0.17, 0.2, 0.3), (0.33, 0.45, 0.45)] {
        let light = Rect::new(
            opening.x + opening.w * inset,
            opening.y + opening.h * rise,
            opening.w * (1.0 - 2.0 * inset),
            opening.h * (1.0 - rise),
        );
        list.push(fill(light, glow, alpha * strength));
    }
    // The arch's shoulders and the light on the stone's top edges.
    let step = (2.0 * ART_PIXEL).min(opening.w / 4.0);
    for x in [opening.x, opening.right() - step] {
        list.push(fill(Rect::new(x, opening.y, step, step), STONE, 1.0));
    }
    list.push(fill(Rect::new(zone.x, zone.y, zone.w, ART_PIXEL), RIM, 1.0));
    if shut {
        list.extend(bars(opening));
    } else {
        let sill = Rect::new(opening.x, zone.bottom() - ART_PIXEL, opening.w, ART_PIXEL);
        list.push(fill(sill, glow, 1.0));
        let stone = Rect::new(zone.center().x - 3.0, zone.y, 6.0, top);
        list.push(fill(stone, USABLE, 1.0));
    }
    list
}

/// An edge exit's band: light that grows toward the room's edge, with a chevron pointing out.
pub(crate) fn edge_draws(zone: Rect, edge: RoomEdge, glow: Rgb, shut: bool) -> Vec<Draw> {
    const BANDS: [f32; 4] = [0.6, 0.4, 0.24, 0.12];
    let mut list = Vec::new();
    let strength = if shut { 0.5 } else { 1.0 };
    // `out` points out of the room.
    let out = match edge {
        RoomEdge::Left => vec2(-1.0, 0.0),
        RoomEdge::Right => vec2(1.0, 0.0),
        RoomEdge::Top => vec2(0.0, -1.0),
        RoomEdge::Bottom => vec2(0.0, 1.0),
    };
    for (i, alpha) in BANDS.iter().enumerate() {
        let (near, far) = (i as f32 / 4.0, (i as f32 + 1.0) / 4.0);
        let band = match edge {
            RoomEdge::Left => Rect::new(zone.x + zone.w * near, zone.y, zone.w / 4.0, zone.h),
            RoomEdge::Right => Rect::new(zone.right() - zone.w * far, zone.y, zone.w / 4.0, zone.h),
            RoomEdge::Top => Rect::new(zone.x, zone.y + zone.h * near, zone.w, zone.h / 4.0),
            RoomEdge::Bottom => {
                Rect::new(zone.x, zone.bottom() - zone.h * far, zone.w, zone.h / 4.0)
            }
        };
        list.push(fill(band, glow, alpha * strength));
    }
    if shut {
        list.extend(bars(zone));
        return list;
    }
    let along = vec2(out.y.abs(), out.x.abs());
    let c = vec2(snap(zone.center().x), snap(zone.center().y));
    for step in -3i32..=3 {
        let at =
            c + along * step as f32 * ART_PIXEL * 1.0 + out * (3 - step.abs()) as f32 * ART_PIXEL;
        let dot = Rect::new(at.x - 2.0, at.y - 2.0, 2.0 * ART_PIXEL, ART_PIXEL * 2.0);
        if let Some(dot) = dot.intersect(zone) {
            list.push(fill(dot, USABLE, 1.0));
        }
    }
    list
}

/// Draws one exit in `zone`. `boss_shut` is the room's own lock while its boss lives; `glow` is
/// the room's lit-line color.
pub fn draw_exit(
    exit: &Exit,
    zone: Rect,
    boss_shut: bool,
    glow: Rgb,
    sprites: &Sprites,
    view: Rect,
) {
    let shut = boss_shut || exit.locked_by.is_some();
    let mut list = if exit.is_door() {
        door_draws(zone, glow, shut)
    } else {
        edge_draws(zone, exit.edge, glow, shut)
    };
    let label = lock_label(exit.locked_by);
    if label.is_some() {
        list.extend(padlock(zone));
    }
    paint(&list, sprites, view);
    let Some(label) = label else {
        return;
    };
    let measured = ui_draw::measure(&label, f32::from(LABEL_SIZE));
    let text = vec2(measured.width, f32::from(LABEL_SIZE));
    let mut at = label_rect(exit.edge, exit.is_door(), zone, text);
    if exit.is_door() {
        // Over the lintel, clear of the padlock.
        at.y = zone.y - text.y - 4.0;
    }
    ui_draw::text(
        &label,
        at.x,
        at.y + measured.offset_y,
        f32::from(LABEL_SIZE),
        LABEL_COLOR,
    );
}

/// The prompt over a door the player can enter: an upward arrow and "Up: enter", above the
/// door, or below it when the room has no space above.
pub fn draw_door_prompt(zone: Rect, room: Rect) {
    const LABEL: &str = "Up: enter";
    const SIZE: u16 = 20;
    let above = zone.y - 44.0 >= room.y;
    let x = zone.center().x;
    let (tip, base) = if above {
        (zone.y - 20.0, zone.y - 6.0)
    } else {
        (zone.bottom() + 6.0, zone.bottom() + 20.0)
    };
    draw_triangle(
        vec2(x, tip),
        vec2(x - 8.0, base),
        vec2(x + 8.0, base),
        WHITE,
    );
    let width = ui_draw::measure(LABEL, f32::from(SIZE)).width;
    let baseline = if above {
        zone.y - 28.0
    } else {
        zone.bottom() + 40.0
    };
    ui_draw::text(LABEL, x - width / 2.0, baseline, f32::from(SIZE), WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLOW: Rgb = (0.25, 0.75, 0.75);

    #[test]
    fn a_way_out_is_drawn_inside_its_zone_open_or_shut() {
        let zone = Rect::new(100.0, 50.0, 48.0, 72.0);
        let edges = [
            RoomEdge::Left,
            RoomEdge::Right,
            RoomEdge::Top,
            RoomEdge::Bottom,
        ];
        for shut in [false, true] {
            let mut lists = vec![door_draws(zone, GLOW, shut), padlock(zone)];
            lists.extend(edges.map(|edge| edge_draws(zone, edge, GLOW, shut)));
            for draw in lists.into_iter().flatten() {
                let (Draw::Piece { dest, .. } | Draw::Fill { dest, .. }) = draw;
                assert!(dest.x >= zone.x - 0.01 && dest.right() <= zone.right() + 0.01);
                assert!(dest.y >= zone.y - 0.01 && dest.bottom() <= zone.bottom() + 0.01);
            }
        }
    }

    #[test]
    fn only_a_shut_way_has_bars() {
        let zone = Rect::new(0.0, 0.0, 48.0, 72.0);
        let barred = |list: &[Draw]| {
            list.iter()
                .any(|d| matches!(d, Draw::Piece { sheet: "grate", .. }))
        };
        assert!(barred(&door_draws(zone, GLOW, true)));
        assert!(!barred(&door_draws(zone, GLOW, false)));
        assert!(barred(&edge_draws(zone, RoomEdge::Left, GLOW, true)));
        assert!(!barred(&edge_draws(zone, RoomEdge::Left, GLOW, false)));
    }
}
