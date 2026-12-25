//! Macroquad drawing of a room's puzzle pieces and platforms, as a pure list of sheet pieces
//! (`scene_tiles`) built from each piece's rectangle and state. Nothing is stretched or drawn
//! outside the rectangle, apart from the rails of a moving platform.
//!
//! - A breakable wall is pale chipped stone with one crack for each hit it has left.
//! - A switch is a lever plate. Off, the lever leans left and its knob breathes slowly; on, it
//!   leans right and the knob burns steadily. Knob and stripe take the switch's tint.
//! - A barrier is a row of iron posts with a core of light in its switch's tint.
//! - A crumbling platform is a brittle slab whose cracks open in stages as its countdown runs;
//!   it shakes in the last quarter and leaves a gap while it is gone.
//! - A moving platform is a riveted plate on two dotted rails with a stop at each end.
//!
//! A broken wall, an open barrier and a gone platform are not drawn at all. Drawing never changes
//! collision.
use hollow_steps::crumble::CrumblePhase;
use hollow_steps::puzzle::{RoomPuzzles, FIRST_SWITCH};
use hollow_steps::sprite::ART_PIXEL;
use hollow_steps::terrain_style::{Point, Rgb};
use macroquad::prelude::Rect;

use crate::scene_tiles::{fill, paint, Draw, Tile};
use crate::sprite_draw::{snap, Sprites};

/// The tint of each switch number, `FIRST_SWITCH` to `LAST_SWITCH`: pale gold (the usable
/// color), orange, lime, green, teal, blue, violet, sand. Never the danger color.
const TINTS: [Rgb; 8] = [
    (1.00, 0.91, 0.69),
    (0.95, 0.60, 0.20),
    (0.72, 0.90, 0.25),
    (0.30, 0.75, 0.35),
    (0.20, 0.62, 0.66),
    (0.35, 0.55, 1.00),
    (0.70, 0.45, 0.95),
    (0.70, 0.55, 0.40),
];
/// The pale stone of what breaks.
/// How strongly a barrier's light shows.
const LIGHT: f32 = 0.65;
const CHIP: Rgb = (0.79, 0.78, 0.85);
const RAIL: Rgb = (0.45, 0.47, 0.58);
const STOP: Rgb = (0.23, 0.22, 0.32);

/// The side of a switch's art, in art pixels.
const SWITCH_ART: f32 = 12.0;
/// Seconds of one slow pulse of a switch that is off.
const PULSE_SECONDS: f32 = 1.6;
/// The stages of a crumbling platform's cracks.
const CRUMBLE_STAGES: f32 = 5.0;
/// The share of the countdown after which the slab shakes.
const SHAKE_FROM: f32 = 0.75;
/// How far it shakes, a share of its height and no more than `SHAKE_MAX` world units.
const SHAKE_FRACTION: f32 = 0.12;
const SHAKE_MAX: f32 = 2.0;
/// How many times a second the shake changes side.
const SHAKE_RATE: f32 = 40.0;
/// The two rails of a path lie this far to each side of the platform's center, dotted this far
/// apart.
const RAIL_GAP: f32 = 4.0;
const RAIL_STEP: f32 = 8.0;
/// The side of the square that marks each end of a path.
const RAIL_STOP: f32 = 8.0;

/// The tint of switch `id` (and of the barriers it opens). A number outside 1 to 8 wraps round,
/// so a file the checks would refuse still draws something.
pub(crate) fn switch_tint(id: u8) -> Rgb {
    TINTS[usize::from(id.saturating_sub(FIRST_SWITCH)) % TINTS.len()]
}

/// A chipped pale edge: dashes of uneven length round the rectangle.
fn chipped_edge(rect: Rect, list: &mut Vec<Draw>) {
    let thick = ART_PIXEL.min(rect.w).min(rect.h);
    let mut dash = |along: f32, length: f32, place: &dyn Fn(f32, f32) -> Rect| {
        let mut at = 0.0;
        let mut i = 0;
        while at < length {
            let run = [10.0, 6.0, 14.0, 8.0][i % 4] + along;
            list.push(fill(place(at, run.min(length - at)), CHIP, 0.75));
            at += run + ART_PIXEL;
            i += 1;
        }
    };
    dash(0.0, rect.w, &|at, run| {
        Rect::new(rect.x + at, rect.y, run, thick)
    });
    dash(2.0, rect.w, &|at, run| {
        Rect::new(rect.x + at, rect.bottom() - thick, run, thick)
    });
    dash(4.0, rect.h, &|at, run| {
        Rect::new(rect.x, rect.y + at, thick, run)
    });
    dash(2.0, rect.h, &|at, run| {
        Rect::new(rect.right() - thick, rect.y + at, thick, run)
    });
}

/// A chipped stone block with `remaining` cracks, evenly spread across it.
pub(crate) fn breakable_draws(rect: Rect, remaining: u8) -> Vec<Draw> {
    let mut list = Tile::new("wall", "idle", 16.0, 16.0).over(rect, false, false);
    chipped_edge(rect, &mut list);
    let crack = Tile::new("crack", "idle", 4.0, 16.0);
    let width = (4.0 * ART_PIXEL).min(rect.w);
    for i in 0..remaining {
        let along = rect.x + rect.w * (f32::from(i) + 1.0) / (f32::from(remaining) + 1.0);
        let x = (along - width / 2.0).clamp(rect.x, rect.right() - width);
        // One crack each, staggered down the wall, so a narrow wall stays readable.
        let height = (16.0 * ART_PIXEL).min(rect.h);
        let y = rect.y + (rect.h - height) * f32::from(i % 3) / 2.0;
        let column = Rect::new(
            x,
            snap(y).clamp(rect.y, rect.bottom() - height),
            width,
            height,
        );
        list.extend(crack.over(column, false, false));
    }
    list
}

/// A lever plate on the floor of its rectangle, in whole art pixels. `time` (seconds) pulses the
/// knob while it is off.
pub(crate) fn switch_draws(rect: Rect, id: u8, on: bool, time: f32) -> Vec<Draw> {
    let full = SWITCH_ART * ART_PIXEL;
    let scale = (rect.w.min(rect.h) / full).floor().max(1.0);
    let (width, height) = ((full * scale).min(rect.w), (full * scale).min(rect.h));
    let dest = Rect::new(
        rect.center().x - width / 2.0,
        rect.bottom() - height,
        width,
        height,
    );
    let pixel = ART_PIXEL * scale;
    let source = Rect::new(
        (SWITCH_ART - width / pixel) / 2.0,
        SWITCH_ART - height / pixel,
        width / pixel,
        height / pixel,
    );
    let (plate, knob, alpha) = if on {
        ("on", "on_tint", 1.0)
    } else {
        let wave = (time * std::f32::consts::TAU / PULSE_SECONDS).sin();
        ("off", "off_tint", 0.55 + 0.2 * wave)
    };
    let piece = |clip, tint, alpha| Draw::Piece {
        sheet: "switch",
        clip,
        frame: 0,
        source,
        dest,
        tint,
        alpha,
    };
    vec![
        piece(plate, (1.0, 1.0, 1.0), 1.0),
        piece(knob, switch_tint(id), alpha),
    ]
}

/// Iron posts with a tinted core, between a cap at each end, in the tint of its switch.
pub(crate) fn barrier_draws(rect: Rect, switch: u8) -> Vec<Draw> {
    let tint = switch_tint(switch);
    let mut list = Tile::new("barrier", "idle", 8.0, 16.0).over(rect, false, false);
    let mut light = Tile::new("barrier", "tint", 8.0, 16.0).tint(tint);
    // Held back so the glow pass does not wash the posts out.
    light.alpha = LIGHT;
    list.extend(light.over(rect, false, false));
    let cap = (2.0 * ART_PIXEL).min(rect.h / 2.0);
    for y in [rect.y, rect.bottom() - cap] {
        list.push(fill(Rect::new(rect.x, y, rect.w, cap), tint, LIGHT));
    }
    list
}

/// A crumbling platform in `phase`; `delay_seconds` is its whole countdown. The shake follows
/// the time left, so it needs no clock and a paused game holds still. Nothing while it is gone.
pub(crate) fn crumble_draws(rect: Rect, delay_seconds: f32, phase: CrumblePhase) -> Vec<Draw> {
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
    let stage = (progress * (CRUMBLE_STAGES - 1.0)).round() as usize;
    Tile::new("crumble", "idle", 16.0, 10.0)
        .frame(stage)
        .over(slab, false, false)
}

/// The rails of a path from `from` to `to` (the platform's center at each end): two dotted
/// lines beside it and a stop at each end. Nothing for a path of no length.
pub(crate) fn rail_draws(from: Point, to: Point) -> Vec<Draw> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dy);
    if length <= 0.0 {
        return Vec::new();
    }
    let (side_x, side_y) = (-dy / length * RAIL_GAP, dx / length * RAIL_GAP);
    let mut list = Vec::new();
    for i in 0..=(length / RAIL_STEP) as u32 {
        let t = i as f32 * RAIL_STEP / length;
        for sign in [1.0, -1.0] {
            let x = from.0 + dx * t + side_x * sign;
            let y = from.1 + dy * t + side_y * sign;
            let dot = Rect::new(x - 1.0, y - 1.0, ART_PIXEL, ART_PIXEL);
            list.push(fill(dot, RAIL, 1.0));
        }
    }
    for (x, y) in [from, to] {
        let half = RAIL_STOP / 2.0;
        list.push(fill(
            Rect::new(x - half, y - half, RAIL_STOP, RAIL_STOP),
            STOP,
            1.0,
        ));
    }
    list
}

/// A moving platform's plate, capped at each end.
pub(crate) fn mover_draws(rect: Rect) -> Vec<Draw> {
    let mut list = Tile::new("mover", "idle", 16.0, 10.0).over(rect, false, false);
    let cap = Tile::new("mover", "end", 4.0, 10.0);
    let width = (4.0 * ART_PIXEL).min(rect.w / 2.0);
    for x in [rect.x, rect.right() - width] {
        list.extend(cap.over(Rect::new(x, rect.y, width, rect.h), false, false));
    }
    list
}

/// Draws the pieces still in the way, and every switch. Call with the world camera set; `view`
/// is the world rectangle the camera shows and `time` is seconds.
pub fn draw_puzzles(puzzles: &RoomPuzzles, sprites: &Sprites, view: Rect, time: f32) {
    let mut list = Vec::new();
    for wall in puzzles
        .breakables()
        .iter()
        .filter(|wall| wall.remaining > 0)
    {
        list.extend(breakable_draws(wall.rect, wall.remaining));
    }
    for switch in puzzles.switches() {
        list.extend(switch_draws(switch.rect, switch.id, switch.on, time));
    }
    for barrier in puzzles
        .barriers()
        .iter()
        .filter(|barrier| !puzzles.is_open(barrier))
    {
        list.extend(barrier_draws(barrier.rect, barrier.switch));
    }
    for crumble in puzzles.crumbles() {
        list.extend(crumble_draws(
            crumble.rect,
            crumble.delay_seconds,
            crumble.phase(),
        ));
    }
    // Every path first, so no rail lies across another platform's plate.
    for mover in puzzles.movers() {
        let placement = mover.placement();
        let ends = [placement.rect(), placement.far_rect()].map(|end| end.center().into());
        list.extend(rail_draws(ends[0], ends[1]));
    }
    for mover in puzzles.movers() {
        list.extend(mover_draws(mover.rect()));
    }
    paint(&list, sprites, view);
}

#[cfg(test)]
mod tests;
