//! Macroquad drawing of a room's puzzle pieces. What each one looks like is a pure draw list
//! (`terrain_style::Shape`, the same list the terrain and hazards use), built here from the
//! piece's rectangle and state, and painted with the terrain's adapter. The looks are fixed for
//! now: everything is a fraction of the piece's own rectangle, so nothing depends on the window.
//!
//! - A breakable wall is a cracked stone block with one crack line for each hit it has left.
//! - A switch is a lever plate: the lever leans one way with a grey knob while it is off, and the
//!   other way with a lit knob in the switch's tint while it is on.
//! - A barrier is a bar block tinted like its switch's number, so the pair can be matched by eye.
//! - A crumbling platform is a sandy slab with hairline cracks. They widen as its countdown
//!   runs, it shakes in the last quarter, and it leaves a gap while it is gone.
//! - A moving platform is a metal plate with rivets, on two thin rails along its path with a
//!   stop at each end.
//!
//! A broken wall, an open barrier and a gone platform are not drawn at all. Drawing never changes
//! collision.
use hollow_steps::crumble::CrumblePhase;
use hollow_steps::puzzle::{RoomPuzzles, FIRST_SWITCH};
use hollow_steps::terrain_style::{Point, Rgb, Rgba, Shape};
use macroquad::prelude::Rect;

use crate::terrain_draw;

/// The tint of each switch number, `FIRST_SWITCH` to `LAST_SWITCH`: red, orange, yellow, green,
/// teal, blue, violet, pink.
const TINTS: [Rgb; 8] = [
    (0.90, 0.30, 0.30),
    (0.95, 0.60, 0.20),
    (0.95, 0.85, 0.25),
    (0.35, 0.80, 0.35),
    (0.25, 0.75, 0.75),
    (0.30, 0.50, 0.95),
    (0.65, 0.40, 0.90),
    (0.95, 0.50, 0.75),
];
const STONE: Rgb = (0.36, 0.33, 0.30);
const STONE_LIT: Rgb = (0.52, 0.48, 0.43);
const STONE_SHADE: Rgb = (0.24, 0.22, 0.20);
const CRACK: Rgb = (0.08, 0.07, 0.06);
const PLATE: Rgb = (0.22, 0.24, 0.30);
const LEVER: Rgb = (0.70, 0.72, 0.78);
const KNOB_OFF: Rgb = (0.42, 0.43, 0.47);
const IRON: Rgb = (0.17, 0.18, 0.22);
const SAND: Rgb = (0.62, 0.54, 0.40);
const SAND_LIT: Rgb = (0.78, 0.70, 0.53);
const SAND_SHADE: Rgb = (0.40, 0.34, 0.25);
const METAL: Rgb = (0.34, 0.40, 0.46);
const METAL_LIT: Rgb = (0.62, 0.70, 0.76);
const METAL_SHADE: Rgb = (0.20, 0.24, 0.29);
const RAIL: Rgb = (0.30, 0.32, 0.36);

/// The edge strips of a block are this fraction of its smaller side, and no more than `RIM_MAX`
/// world units, so a big wall does not get a huge rim.
const RIM_FRACTION: f32 = 0.12;
const RIM_MAX: f32 = 4.0;
const CRACK_THICKNESS: f32 = 2.0;
const LEVER_THICKNESS: f32 = 3.0;
/// A crumbling platform's cracks, from the first stand to the moment it goes.
const HAIRLINE: f32 = 1.0;
const WIDEST_CRACK: f32 = 4.0;
/// About one crack for this much width, at least two.
const CRACK_SPACING: f32 = 24.0;
/// The share of the countdown after which the slab shakes.
const SHAKE_FROM: f32 = 0.75;
/// How far it shakes, a share of its height and no more than `SHAKE_MAX` world units.
const SHAKE_FRACTION: f32 = 0.12;
const SHAKE_MAX: f32 = 2.0;
/// How many times a second the shake changes side.
const SHAKE_RATE: f32 = 40.0;
/// The two rails of a path lie this far to each side of the platform's center.
const RAIL_GAP: f32 = 3.0;
const RAIL_THICKNESS: f32 = 1.5;
/// The side of the square that marks each end of a path.
const RAIL_STOP: f32 = 8.0;
/// The side of a plate's rivet, a share of its height and no more than `RIM_MAX`.
const RIVET_FRACTION: f32 = 0.25;

/// The tint of switch `id` (and of the barriers it opens). A number outside 1 to 8 wraps round,
/// so a file the checks would refuse still draws something.
pub(crate) fn switch_tint(id: u8) -> Rgb {
    TINTS[usize::from(id.saturating_sub(FIRST_SWITCH)) % TINTS.len()]
}

fn rim(rect: Rect) -> f32 {
    (rect.w.min(rect.h) * RIM_FRACTION).min(RIM_MAX)
}

fn fill(rect: Rect, color: Rgb) -> Shape {
    Shape::rect(rect.x, rect.y, rect.w, rect.h, Rgba::opaque(color))
}

/// A cracked stone block: lit top, shaded bottom, and `remaining` crack lines, evenly spread
/// across it and leaning alternately one way and the other.
pub(crate) fn breakable_shapes(rect: Rect, remaining: u8) -> Vec<Shape> {
    let edge = rim(rect);
    let mut shapes = vec![
        fill(rect, STONE),
        fill(Rect::new(rect.x, rect.y, rect.w, edge), STONE_LIT),
        fill(
            Rect::new(rect.x, rect.bottom() - edge, rect.w, edge),
            STONE_SHADE,
        ),
    ];
    let count = f32::from(remaining);
    for crack in 0..remaining {
        let along = rect.x + rect.w * (f32::from(crack) + 1.0) / (count + 1.0);
        let lean = if crack % 2 == 0 { 1.0 } else { -1.0 } * rect.w * 0.06;
        let (top, bottom): (Point, Point) = (
            (along - lean, rect.y + rect.h * 0.1),
            (along + lean, rect.y + rect.h * 0.9),
        );
        shapes.push(Shape::line(
            top,
            bottom,
            CRACK_THICKNESS,
            Rgba::opaque(CRACK),
        ));
    }
    shapes
}

/// A lever plate: a base with a stripe in the switch's tint, and a lever with a knob. Off, the
/// lever leans left and the knob is grey; on, it leans right and the knob is the tint, lit.
pub(crate) fn switch_shapes(rect: Rect, id: u8, on: bool) -> Vec<Shape> {
    let tint = switch_tint(id);
    let base = Rect::new(rect.x, rect.y + rect.h * 0.6, rect.w, rect.h * 0.4);
    let stripe = Rect::new(base.x, base.y, base.w, base.h * 0.3);
    let pivot: Point = (rect.center().x, base.y);
    let lean = if on { 0.3 } else { -0.3 };
    let tip: Point = (pivot.0 + rect.w * lean, rect.y + rect.h * 0.15);
    let size = rect.w.min(rect.h) * 0.25;
    let knob = Rect::new(tip.0 - size / 2.0, tip.1 - size / 2.0, size, size);
    vec![
        fill(base, PLATE),
        fill(stripe, tint),
        Shape::line(pivot, tip, LEVER_THICKNESS, Rgba::opaque(LEVER)),
        fill(knob, if on { tint } else { KNOB_OFF }),
    ]
}

/// A bar block: an iron body, a cap at each end and upright bars, in the tint of its switch.
/// The bars are about one for each 8 units of width, at least two.
pub(crate) fn barrier_shapes(rect: Rect, switch: u8) -> Vec<Shape> {
    let tint = switch_tint(switch);
    let edge = rim(rect);
    let bars = (rect.w / 8.0).floor().max(2.0);
    let slot = rect.w / bars;
    let mut shapes = vec![
        fill(rect, IRON),
        fill(Rect::new(rect.x, rect.y, rect.w, edge), tint),
        fill(Rect::new(rect.x, rect.bottom() - edge, rect.w, edge), tint),
    ];
    for bar in 0..bars as u32 {
        let x = rect.x + slot * (bar as f32 + 0.5) - slot * 0.2;
        shapes.push(fill(
            Rect::new(x, rect.y + edge, slot * 0.4, rect.h - 2.0 * edge),
            tint,
        ));
    }
    shapes
}

/// A crumbling platform in `phase`; `delay_seconds` is its whole countdown. The shake follows
/// the time left, so it needs no clock and a paused game holds still. Nothing while it is gone.
pub(crate) fn crumble_shapes(rect: Rect, delay_seconds: f32, phase: CrumblePhase) -> Vec<Shape> {
    let (progress, shift) = match phase {
        CrumblePhase::Ready => (0.0, 0.0),
        CrumblePhase::Counting { left } => {
            let progress = (1.0 - left / delay_seconds).clamp(0.0, 1.0);
            let side = if (left * SHAKE_RATE) as i32 % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let far = (rect.h * SHAKE_FRACTION).min(SHAKE_MAX);
            let shift = if progress >= SHAKE_FROM {
                side * far
            } else {
                0.0
            };
            (progress, shift)
        }
        CrumblePhase::Gone { .. } => return Vec::new(),
    };
    let slab = Rect::new(rect.x + shift, rect.y, rect.w, rect.h);
    let edge = rim(slab);
    let mut shapes = vec![
        fill(slab, SAND),
        fill(Rect::new(slab.x, slab.y, slab.w, edge), SAND_LIT),
        fill(
            Rect::new(slab.x, slab.bottom() - edge, slab.w, edge),
            SAND_SHADE,
        ),
    ];
    let thickness = HAIRLINE + (WIDEST_CRACK - HAIRLINE) * progress;
    let cracks = (slab.w / CRACK_SPACING).floor().max(2.0) as u32;
    let slot = slab.w / cracks as f32;
    for crack in 0..cracks {
        // A broken line: down from the top, a kink, then on to the bottom.
        let along = slab.x + slot * (crack as f32 + 0.5);
        let lean = if crack % 2 == 0 { 0.2 } else { -0.2 } * slot;
        let kink: Point = (along + lean, slab.y + slab.h * 0.5);
        for end in [
            (along - lean, slab.y + slab.h * 0.1),
            (along, slab.y + slab.h * 0.9),
        ] {
            shapes.push(Shape::line(end, kink, thickness, Rgba::opaque(CRACK)));
        }
    }
    shapes
}

/// The rails of a path from `from` to `to` (the platform's center at each end): two lines
/// beside it and a stop at each end. Nothing for a path of no length.
pub(crate) fn rail_shapes(from: Point, to: Point) -> Vec<Shape> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dy);
    if length <= 0.0 {
        return Vec::new();
    }
    let (side_x, side_y) = (-dy / length * RAIL_GAP, dx / length * RAIL_GAP);
    let mut shapes: Vec<Shape> = [1.0, -1.0]
        .iter()
        .map(|sign| {
            Shape::line(
                (from.0 + side_x * sign, from.1 + side_y * sign),
                (to.0 + side_x * sign, to.1 + side_y * sign),
                RAIL_THICKNESS,
                Rgba::opaque(RAIL),
            )
        })
        .collect();
    for (x, y) in [from, to] {
        let half = RAIL_STOP / 2.0;
        let stop = Rect::new(x - half, y - half, RAIL_STOP, RAIL_STOP);
        shapes.push(fill(stop, METAL_SHADE));
    }
    shapes
}

/// A moving platform's plate: lit top, shaded bottom and a rivet near each end.
pub(crate) fn mover_shapes(rect: Rect) -> Vec<Shape> {
    let edge = rim(rect);
    let rivet = (rect.h * RIVET_FRACTION).min(RIM_MAX).min(rect.w / 4.0);
    let y = rect.center().y - rivet / 2.0;
    vec![
        fill(rect, METAL),
        fill(Rect::new(rect.x, rect.y, rect.w, edge), METAL_LIT),
        fill(
            Rect::new(rect.x, rect.bottom() - edge, rect.w, edge),
            METAL_SHADE,
        ),
        fill(Rect::new(rect.x + rivet, y, rivet, rivet), METAL_LIT),
        fill(
            Rect::new(rect.right() - 2.0 * rivet, y, rivet, rivet),
            METAL_LIT,
        ),
    ]
}

/// Draws the pieces still in the way, and every switch. Call with the world camera set; `view`
/// is the world rectangle the camera shows.
pub fn draw_puzzles(puzzles: &RoomPuzzles, view: Rect) {
    for wall in puzzles
        .breakables()
        .iter()
        .filter(|wall| wall.remaining > 0)
    {
        terrain_draw::draw_shapes(&breakable_shapes(wall.rect, wall.remaining), view);
    }
    for switch in puzzles.switches() {
        terrain_draw::draw_shapes(&switch_shapes(switch.rect, switch.id, switch.on), view);
    }
    for barrier in puzzles
        .barriers()
        .iter()
        .filter(|barrier| !puzzles.is_open(barrier))
    {
        terrain_draw::draw_shapes(&barrier_shapes(barrier.rect, barrier.switch), view);
    }
    for crumble in puzzles.crumbles() {
        let shapes = crumble_shapes(crumble.rect, crumble.delay_seconds, crumble.phase());
        terrain_draw::draw_shapes(&shapes, view);
    }
    // Every path first, so no rail lies across another platform's plate.
    for mover in puzzles.movers() {
        let placement = mover.placement();
        let ends = [placement.rect(), placement.far_rect()].map(|end| end.center().into());
        terrain_draw::draw_shapes(&rail_shapes(ends[0], ends[1]), view);
    }
    for mover in puzzles.movers() {
        terrain_draw::draw_shapes(&mover_shapes(mover.rect()), view);
    }
}

#[cfg(test)]
mod tests;
