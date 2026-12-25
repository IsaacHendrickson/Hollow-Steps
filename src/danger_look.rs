//! The look of danger areas (warnings, blasts, rings, landing marks) as pixel marks, and the
//! blasts still being shown. Pure: `scene_danger` draws the marks. Every mark stays inside the
//! area it stands for, and the edge marks reach its border, so what is seen is what hits.

use macroquad::math::{vec2, Rect, Vec2};

use crate::sprite::ART_PIXEL;

/// Opacity of the soft wash over a whole area, before the warning's pulse.
const FILL_ALPHA: f32 = 0.10;
const PULSE_ALPHA: f32 = 0.16;
/// Edge dash and gap, in world pixels.
const DASH: f32 = 8.0;
const GAP: f32 = 4.0;
/// How long a blast stays on screen after it has hit, in seconds.
pub const BOOM_SECONDS: f32 = 0.24;

/// One filled rectangle: where, how opaque, and whether it takes the hot core color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub rect: Rect,
    pub alpha: f32,
    pub hot: bool,
}

fn mark(x: f32, y: f32, w: f32, h: f32, alpha: f32) -> Mark {
    Mark {
        rect: Rect::new(x, y, w, h),
        alpha,
        hot: false,
    }
}

/// How one warning looks now. `edge_width` and `edge_alpha` are the attack's authored outline;
/// `pulse` is its flash strength (0 to 1) and `clock` moves the embers.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub edge_width: f32,
    pub edge_alpha: f32,
    pub pulse: f32,
    pub clock: f32,
}

impl Style {
    fn fill(&self) -> f32 {
        FILL_ALPHA + PULSE_ALPHA * self.pulse.clamp(0.0, 1.0)
    }
}

/// A rectangular area: a wash, a broken edge with solid corners, and embers rising inside.
pub fn rect_marks(area: Rect, style: Style) -> Vec<Mark> {
    let mut marks = Vec::new();
    if area.w <= 0.0 || area.h <= 0.0 {
        return marks;
    }
    marks.push(mark(area.x, area.y, area.w, area.h, style.fill()));
    let thick = style
        .edge_width
        .max(ART_PIXEL)
        .min(area.w / 2.0)
        .min(area.h / 2.0);
    let corner = (DASH * 1.5).min(area.w / 2.0).min(area.h / 2.0);
    for (length, horizontal) in [(area.w, true), (area.h, false)] {
        let mut spans = vec![(0.0, corner), (length - corner, corner)];
        let mut at = corner + GAP;
        while at < length - corner - GAP {
            spans.push((at, DASH.min(length - corner - GAP - at)));
            at += DASH + GAP;
        }
        for (start, size) in spans {
            for far in [false, true] {
                let rect = if horizontal {
                    let y = if far { area.bottom() - thick } else { area.y };
                    mark(area.x + start, y, size, thick, style.edge_alpha)
                } else {
                    let x = if far { area.right() - thick } else { area.x };
                    mark(x, area.y + start, thick, size, style.edge_alpha)
                };
                marks.push(rect);
            }
        }
    }
    embers(&mut marks, area, style, |_| true);
    marks
}

/// A circular area: the same wash, broken edge and embers.
pub fn circle_marks(center: Vec2, radius: f32, style: Style) -> Vec<Mark> {
    let mut marks = Vec::new();
    if radius <= ART_PIXEL {
        return marks;
    }
    let fill = style.fill();
    let mut y = -radius;
    while y + ART_PIXEL <= radius {
        // The row's edge farther from the middle decides how wide it may be.
        let far = y.abs().max((y + ART_PIXEL).abs());
        let half = (radius * radius - far * far).max(0.0).sqrt();
        if half > 0.0 {
            marks.push(mark(
                center.x - half,
                center.y + y,
                half * 2.0,
                ART_PIXEL,
                fill,
            ));
        }
        y += ART_PIXEL;
    }
    let dashes = ((std::f32::consts::TAU * radius) / (DASH + GAP))
        .round()
        .max(4.0);
    let thick = style.edge_width.max(ART_PIXEL);
    ring_cells(center, radius, thick, |at| {
        let turn = (at - center).to_angle() / std::f32::consts::TAU;
        if (turn * dashes).rem_euclid(1.0) < DASH / (DASH + GAP) {
            marks.push(mark(
                at.x - 1.0,
                at.y - 1.0,
                ART_PIXEL,
                ART_PIXEL,
                style.edge_alpha,
            ));
        }
    });
    let bounds = Rect::new(
        center.x - radius,
        center.y - radius,
        radius * 2.0,
        radius * 2.0,
    );
    embers(&mut marks, bounds, style, |at| {
        at.distance(center) < radius - ART_PIXEL * 2.0
    });
    marks
}

/// Calls `cell` with the middle of every art pixel in the band just inside `radius`.
fn ring_cells(center: Vec2, radius: f32, thick: f32, mut cell: impl FnMut(Vec2)) {
    let outer = radius - 1.0;
    let inner = (radius - thick - 1.0).max(0.0);
    let steps = (radius / ART_PIXEL).ceil() as i32;
    for row in -steps..steps {
        for column in -steps..steps {
            let offset = vec2(column as f32 + 0.5, row as f32 + 0.5) * ART_PIXEL;
            let distance = offset.length();
            if distance <= outer && distance > inner {
                cell(center + offset);
            }
        }
    }
}

fn embers(marks: &mut Vec<Mark>, area: Rect, style: Style, inside: impl Fn(Vec2) -> bool) {
    let count = (area.w / 14.0).floor().min(24.0) as u32;
    if area.h < ART_PIXEL * 4.0 || area.w < ART_PIXEL * 4.0 {
        return;
    }
    for index in 0..count {
        let seed = index as f32 * 0.618_034;
        let x = area.x + (seed + 0.13).fract() * (area.w - ART_PIXEL);
        let rise = (seed * 3.0 + style.clock * 0.9).rem_euclid(1.0);
        let y = area.bottom() - ART_PIXEL - rise * (area.h - ART_PIXEL);
        if inside(vec2(x + 1.0, y + 1.0)) {
            let alpha = style.edge_alpha * (1.0 - rise);
            marks.push(mark(x, y, ART_PIXEL, ART_PIXEL, alpha));
        }
    }
}

/// A blast `age` seconds after it hit: a flash over the whole circle, then a thinning ring.
/// `flash` false (Reduce flashing) leaves out the flash.
pub fn boom_marks(center: Vec2, radius: f32, age: f32, flash: bool) -> Vec<Mark> {
    let progress = (age / BOOM_SECONDS).clamp(0.0, 1.0);
    let mut marks = Vec::new();
    if flash && progress < 0.25 {
        let style = Style {
            edge_width: ART_PIXEL,
            edge_alpha: 0.0,
            pulse: 1.0,
            clock: 0.0,
        };
        marks = circle_marks(center, radius, style);
        marks.retain(|m| m.alpha > 0.0);
        for m in &mut marks {
            m.alpha = 0.7;
            m.hot = true;
        }
    }
    let fade = 1.0 - progress;
    let thick = ART_PIXEL + 6.0 * fade;
    ring_cells(center, radius, thick, |at| {
        marks.push(mark(
            at.x - 1.0,
            at.y - 1.0,
            ART_PIXEL,
            ART_PIXEL,
            0.35 + 0.6 * fade,
        ));
    });
    marks
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boom {
    pub center: Vec2,
    pub radius: f32,
    pub age: f32,
}

/// The blasts on screen. The rules may report one as exploded for a single tick, or keep a
/// boss's ring marked so until the next one is planted; each shows once, for `BOOM_SECONDS`.
#[derive(Clone, Debug, Default)]
pub struct Booms {
    live: Vec<Boom>,
    /// What the last tick reported, so a lasting mark does not show again.
    reported: Vec<(Vec2, f32)>,
}

impl Booms {
    pub fn live(&self) -> &[Boom] {
        &self.live
    }

    pub fn clear(&mut self) {
        self.live.clear();
        self.reported.clear();
    }

    /// Ages what is showing and adds each of `exploded` (center, radius) that the last tick
    /// did not report.
    pub fn tick(&mut self, exploded: impl IntoIterator<Item = (Vec2, f32)>, dt: f32) {
        for boom in &mut self.live {
            boom.age += dt.max(0.0);
        }
        self.live.retain(|boom| boom.age < BOOM_SECONDS);
        let now: Vec<(Vec2, f32)> = exploded.into_iter().collect();
        for &(center, radius) in &now {
            if !self.reported.contains(&(center, radius)) {
                self.live.push(Boom {
                    center,
                    radius,
                    age: 0.0,
                });
            }
        }
        self.reported = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLE: Style = Style {
        edge_width: 3.0,
        edge_alpha: 0.9,
        pulse: 1.0,
        clock: 0.4,
    };

    #[test]
    fn a_rect_warning_fills_exactly_its_area() {
        let area = Rect::new(13.0, 7.0, 90.0, 40.0);
        let marks = rect_marks(area, STYLE);
        let mut union = marks[0].rect;
        for m in &marks {
            assert!(m.rect.x >= area.x - 0.001 && m.rect.right() <= area.right() + 0.001);
            assert!(m.rect.y >= area.y - 0.001 && m.rect.bottom() <= area.bottom() + 0.001);
            union = union.combine_with(m.rect);
        }
        assert_eq!(union, area);
        assert!(rect_marks(Rect::new(0.0, 0.0, 0.0, 10.0), STYLE).is_empty());
    }

    #[test]
    fn circle_marks_stay_inside_and_reach_the_border() {
        let center = vec2(101.0, 55.0);
        let radius = 56.0;
        for marks in [
            circle_marks(center, radius, STYLE),
            boom_marks(center, radius, 0.0, true),
        ] {
            let mut farthest: f32 = 0.0;
            for m in &marks {
                let r = m.rect;
                for corner in [
                    vec2(r.x, r.y),
                    vec2(r.right(), r.y),
                    vec2(r.x, r.bottom()),
                    vec2(r.right(), r.bottom()),
                ] {
                    farthest = farthest.max(corner.distance(center));
                }
            }
            assert!(
                farthest <= radius + 0.5 && farthest >= radius - 2.0,
                "{farthest}"
            );
        }
    }

    #[test]
    fn a_blast_shows_once_and_then_ends() {
        let mut booms = Booms::default();
        let hit = [(vec2(1.0, 2.0), 20.0)];
        booms.tick(hit, 0.01);
        booms.tick(hit, 0.01);
        assert_eq!(booms.live().len(), 1, "hit-stop repeats the report");
        booms.tick(hit, BOOM_SECONDS);
        booms.tick(hit, 0.01);
        assert!(
            booms.live().is_empty(),
            "a lasting mark does not show again"
        );
        booms.tick([], 0.01);
        booms.tick(hit, 0.01);
        assert_eq!(booms.live().len(), 1, "the next blast there shows");
        let calm = boom_marks(Vec2::ZERO, 20.0, 0.0, false);
        assert!(calm.iter().all(|m| !m.hot));
    }
}
