//! Draws danger areas from `hollow_steps::danger_look`. Call with the world camera set.

use hollow_steps::danger_look::{self, Mark, Style};
use hollow_steps::enemy_attack::{AttackShape, AttackWarning};
use macroquad::prelude::*;

/// The color of everything that hurts (`docs/art-direction.md`).
const DANGER: (f32, f32, f32) = (1.0, 0.31, 0.427);
const HOT: (f32, f32, f32) = (1.0, 0.94, 0.75);
/// Outline of a blast, ring or landing mark, which have no authored feedback.
const EDGE_WIDTH: f32 = 2.0;
const EDGE_ALPHA: f32 = 0.9;

fn marks(marks: Vec<Mark>, tint: (f32, f32, f32)) {
    for m in marks {
        let (r, g, b) = if m.hot { HOT } else { tint };
        draw_rectangle(
            m.rect.x,
            m.rect.y,
            m.rect.w,
            m.rect.h,
            Color::new(r, g, b, m.alpha),
        );
    }
}

fn plain(clock: f32) -> Style {
    Style {
        edge_width: EDGE_WIDTH,
        edge_alpha: EDGE_ALPHA,
        pulse: 0.0,
        clock,
    }
}

/// An attack's warned area, in its own tint and authored outline.
pub fn warning(origin: Vec2, warning: AttackWarning, clock: f32) {
    let center = warning.attack.center(origin);
    let size = Vec2::from(warning.attack.size);
    let feedback = warning.feedback;
    let style = Style {
        edge_width: feedback.outline_width,
        edge_alpha: feedback.outline_alpha,
        pulse: warning.strength,
        clock,
    };
    let area = match warning.attack.shape {
        AttackShape::Rect => {
            let at = center - size / 2.0;
            danger_look::rect_marks(Rect::new(at.x, at.y, size.x, size.y), style)
        }
        AttackShape::Circle => danger_look::circle_marks(center, size.x / 2.0, style),
    };
    marks(area, feedback.tint);
}

/// A blast or ring on its way.
pub fn pending_circle(center: Vec2, radius: f32, clock: f32) {
    marks(
        danger_look::circle_marks(center, radius, plain(clock)),
        DANGER,
    );
}

/// Where a boss will come down.
pub fn landing(area: Rect, clock: f32) {
    marks(danger_look::rect_marks(area, plain(clock)), DANGER);
}

pub fn boom(center: Vec2, radius: f32, age: f32, flash: bool) {
    marks(danger_look::boom_marks(center, radius, age, flash), DANGER);
}
