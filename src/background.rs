//! Parallax background layers: procedural shapes behind a room's terrain.
//!
//! Pure data and math, no drawing. A room file lists layers back to front in its `layout`
//! (`background`); each layer is a color, a depth factor and a few shapes. The front end
//! draws them first, through the same camera as the world, each moved by
//! `parallax_offset` so far layers slide less than near ones. No art files are involved.
//!
//! Shapes are placed in room coordinates, as they appear when the camera rests against the
//! room's top-left corner. At any other camera position a layer is shifted by its offset, so
//! `depth` 1 stays pinned to the world and `depth` 0 stays pinned to the screen.

use macroquad::math::{Rect, Vec2};
use serde::{Deserialize, Serialize};

/// Most layers a room may have.
pub const MAX_LAYERS: usize = 8;
/// Most shapes a layer may have.
pub const MAX_SHAPES: usize = 64;
/// Largest absolute coordinate or size a shape may use, in pixels.
pub const MAX_EXTENT: f32 = 100_000.0;

/// One procedural shape, in room coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Shape {
    /// A rectangle whose top-left corner is `(x, y)`.
    Rect { x: f32, y: f32, w: f32, h: f32 },
    /// A filled circle around `(x, y)`.
    Circle { x: f32, y: f32, radius: f32 },
    /// A filled triangle through three points, e.g. a ridge or a spike.
    Triangle {
        a: (f32, f32),
        b: (f32, f32),
        c: (f32, f32),
    },
    /// A landmark sprite from `assets/props/`, centered on `(x, y)`. It keeps its own colors.
    Prop {
        art: Prop,
        x: f32,
        y: f32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        flip: bool,
    },
}

/// The landmark sprites a layer can place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Prop {
    Moon,
    MoonWindow,
    ShrineWindow,
    TallWindow,
    Skylight,
    Lantern,
    Banner,
    Gong,
    Spout,
    Hearth,
    EmberSun,
}

impl Prop {
    pub const ALL: [Prop; 11] = [
        Self::Moon,
        Self::MoonWindow,
        Self::ShrineWindow,
        Self::TallWindow,
        Self::Skylight,
        Self::Lantern,
        Self::Banner,
        Self::Gong,
        Self::Spout,
        Self::Hearth,
        Self::EmberSun,
    ];

    /// Where the glowing part sits from the sprite's center, in world pixels.
    pub fn glow_at(self, flip: bool) -> (f32, f32) {
        let (x, y) = match self {
            Self::Lantern => (0.0, 160.0),
            Self::MoonWindow => (10.0, -12.0),
            Self::TallWindow => (0.0, -272.0),
            Self::Hearth => (0.0, 80.0),
            _ => (0.0, 0.0),
        };
        (if flip { -x } else { x }, y)
    }

    /// The picture's name in `assets/props/`.
    pub fn file(self) -> &'static str {
        match self {
            Self::Moon => "moon",
            Self::MoonWindow => "moon_window",
            Self::ShrineWindow => "shrine_window",
            Self::TallWindow => "tall_window",
            Self::Skylight => "skylight",
            Self::Lantern => "lantern",
            Self::Banner => "banner",
            Self::Gong => "gong",
            Self::Spout => "spout",
            Self::Hearth => "hearth",
            Self::EmberSun => "ember_sun",
        }
    }
}

/// One background layer. Layers are drawn in the order they are listed, first at the back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackgroundLayer {
    /// 0 stays fixed on the screen, 1 moves with the world, in between slides slower than
    /// the world (farther away).
    pub depth: f32,
    /// Red, green, blue and alpha, 0 to 255.
    pub color: (u8, u8, u8, u8),
    pub shapes: Vec<Shape>,
}

impl Shape {
    fn validate(&self) -> Result<(), String> {
        let in_reach = |value: f32| value.is_finite() && value.abs() <= MAX_EXTENT;
        let sized = |value: f32| in_reach(value) && value > 0.0;
        let ok = match *self {
            Self::Rect { x, y, w, h } => in_reach(x) && in_reach(y) && sized(w) && sized(h),
            Self::Circle { x, y, radius } => in_reach(x) && in_reach(y) && sized(radius),
            Self::Triangle { a, b, c } => [a, b, c]
                .iter()
                .all(|point| in_reach(point.0) && in_reach(point.1)),
            Self::Prop { x, y, .. } => in_reach(x) && in_reach(y),
        };
        if ok {
            Ok(())
        } else {
            Err(format!(
                "must be finite, within {MAX_EXTENT} pixels, with a positive size"
            ))
        }
    }
}

impl BackgroundLayer {
    pub fn validate(&self) -> Result<(), String> {
        if !self.depth.is_finite() || !(0.0..=1.0).contains(&self.depth) {
            return Err("depth must be between 0 and 1".into());
        }
        if self.shapes.is_empty() {
            return Err("needs at least one shape".into());
        }
        if self.shapes.len() > MAX_SHAPES {
            return Err(format!("has more than {MAX_SHAPES} shapes"));
        }
        for (index, shape) in self.shapes.iter().enumerate() {
            shape
                .validate()
                .map_err(|error| format!("shape {index} {error}"))?;
        }
        Ok(())
    }
}

/// The layers of a room with `bounds` seen in a mirror, on a screen `view_width` wide. A layer
/// that slides with parallax is mirrored about its own line, so each thing in it shows up on the
/// screen exactly opposite where it did. Mirroring twice gives the layers back.
pub fn mirrored(layers: &[BackgroundLayer], bounds: Rect, view_width: f32) -> Vec<BackgroundLayer> {
    layers
        .iter()
        .map(|layer| {
            let depth = layer.depth.clamp(0.0, 1.0);
            let width = bounds.w.min(view_width) + (bounds.w - view_width).max(0.0) * depth;
            let sum = 2.0 * bounds.x + width;
            let mut layer = layer.clone();
            for shape in &mut layer.shapes {
                match shape {
                    Shape::Rect { x, w, .. } => *x = sum - *x - *w,
                    Shape::Circle { x, .. } => *x = sum - *x,
                    Shape::Triangle { a, b, c } => {
                        for point in [a, b, c] {
                            point.0 = sum - point.0;
                        }
                    }
                    Shape::Prop { x, flip, .. } => {
                        *x = sum - *x;
                        *flip = !*flip;
                    }
                }
            }
            layer
        })
        .collect()
}

/// Where the first copy of a sideways-tiling theme layer starts, in screen pixels: it slides
/// `depth` as far as the camera travels (`travel` out of `furthest`), the other way round in a
/// mirrored room. The result is in `-width..=0`.
pub fn tile_start(travel: f32, furthest: f32, depth: f32, width: f32, mirrored: bool) -> f32 {
    let slid = if mirrored {
        (furthest - travel) * depth
    } else {
        -travel * depth
    };
    slid.rem_euclid(width) - width
}

/// Checks a room's layers, naming the first one that is wrong.
pub fn validate(layers: &[BackgroundLayer]) -> Result<(), String> {
    if layers.len() > MAX_LAYERS {
        return Err(format!("background has more than {MAX_LAYERS} layers"));
    }
    for (index, layer) in layers.iter().enumerate() {
        layer
            .validate()
            .map_err(|error| format!("background layer {index}: {error}"))?;
    }
    Ok(())
}

/// How far to move a layer from where its shapes were placed, so it parallaxes.
///
/// `view_top_left` is the top-left of what the camera shows (before any screen shake, so the
/// shake moves every layer together), `bounds` the room and `view` the size of the screen.
/// The camera's travel from the room's top-left is clamped to what it can actually travel in
/// this room, so the offset never grows past the room's edges. On an axis where the room is
/// no larger than the view the camera cannot travel, and the offset is zero.
///
/// With `depth` 1 the offset is zero (the layer moves with the world); with `depth` 0 it
/// equals the travel (the layer stays still on the screen). A depth outside 0 to 1 is
/// clamped, and a non-finite one counts as 1.
pub fn parallax_offset(view_top_left: Vec2, bounds: Rect, view: Vec2, depth: f32) -> Vec2 {
    let depth = if depth.is_finite() {
        depth.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let travel = |top_left: f32, start: f32, length: f32, view: f32| {
        let furthest = (length - view).max(0.0);
        if top_left.is_finite() && furthest.is_finite() {
            (top_left - start).clamp(0.0, furthest)
        } else {
            0.0
        }
    };
    Vec2::new(
        travel(view_top_left.x, bounds.x, bounds.w, view.x),
        travel(view_top_left.y, bounds.y, bounds.h, view.y),
    ) * (1.0 - depth)
}

#[cfg(test)]
mod tests;
