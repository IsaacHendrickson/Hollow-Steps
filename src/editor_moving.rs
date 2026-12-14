//! Pure moving-platform editing for the room draft: add one beside the spawn, move it (the whole
//! path goes along), move the far end of its path, change its size, speed and pause. Every edit
//! is checked with `RoomLayout::validate_geometry` on a copy, so a refused edit leaves the draft
//! as it was. Deleting is `RoomDraft::delete(Selection::Mover)`. `docs/puzzles.md`.
use macroquad::math::{Rect, Vec2};

use crate::editor::{RoomDraft, RoomLayout, Selection};
use crate::editor_puzzle::resized;
use crate::moving::MovingPlatformPlacement;

/// What a new platform looks like; the author then edits each one's own numbers.
const NEW_SIZE: (f32, f32) = (64.0, 16.0);
const NEW_PATH: f32 = 128.0;
const NEW_SPEED: f32 = 80.0;
const NEW_PAUSE_SECONDS: f32 = 0.5;
/// Half the player's width, which a new platform keeps clear of the spawn point, plus a margin.
const SPAWN_CLEARANCE: f32 = 16.0 + 16.0;
/// How many places on each side of the spawn a new platform tries.
const PLACES: u16 = 12;

/// What the editor panel edits for one platform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoverFields {
    pub width: f32,
    pub height: f32,
    pub speed: f32,
    pub pause_seconds: f32,
}

impl RoomLayout {
    /// Moves platform `index` so it starts centered at `center`. Its far end goes along, so the
    /// path keeps its shape, and both ends stay inside the room.
    pub(crate) fn move_mover(&mut self, index: usize, center: Vec2) -> Result<(), String> {
        if !center.is_finite() {
            return Err("position must be finite".into());
        }
        let room = self.rect();
        let piece = self
            .movers
            .get_mut(index)
            .ok_or("missing moving platform")?;
        let (x, y, w, h) = piece.rect;
        let (to_x, to_y) = piece.to;
        let dx = (center.x - w / 2.0 - x)
            .max(room.x - x.min(to_x))
            .min(room.right() - w - x.max(to_x));
        let dy = (center.y - h / 2.0 - y)
            .max(room.y - y.min(to_y))
            .min(room.bottom() - h - y.max(to_y));
        piece.rect = (x + dx, y + dy, w, h);
        piece.to = (to_x + dx, to_y + dy);
        Ok(())
    }

    /// Moves the far end of platform `index`'s path so the platform is centered at `center`
    /// there, kept inside the room. The start stays.
    pub(crate) fn move_mover_end(&mut self, index: usize, center: Vec2) -> Result<(), String> {
        if !center.is_finite() {
            return Err("position must be finite".into());
        }
        let room = self.rect();
        let piece = self
            .movers
            .get_mut(index)
            .ok_or("missing moving platform")?;
        let (_, _, w, h) = piece.rect;
        piece.to = (
            (center.x - w / 2.0).max(room.x).min(room.right() - w),
            (center.y - h / 2.0).max(room.y).min(room.bottom() - h),
        );
        Ok(())
    }
}

impl RoomDraft {
    /// Adds a platform standing on the floor beside the spawn point, going away from it: to the
    /// right, or to the left when the right side has no room. Returns its selection. Drag it and
    /// its far end where they belong.
    pub fn add_mover(&mut self) -> Result<Selection, String> {
        let (spawn_x, _) = self.layout.spawn;
        let (width, height) = NEW_SIZE;
        let top = self.layout.floor_y - height;
        let room = self.layout.rect();
        let right = (0..PLACES).map(|k| {
            let x = spawn_x + SPAWN_CLEARANCE + f32::from(k) * width;
            (x, (x + NEW_PATH).min(room.right() - width))
        });
        let left = (0..PLACES).map(|k| {
            let x = spawn_x - SPAWN_CLEARANCE - f32::from(k + 1) * width;
            (x, (x - NEW_PATH).max(room.x))
        });
        let mut error = "no room beside the spawn point for a moving platform".to_owned();
        for (x, far) in right.chain(left) {
            let place = MovingPlatformPlacement {
                rect: (x, top, width, height),
                to: (far, top),
                speed: NEW_SPEED,
                pause_seconds: NEW_PAUSE_SECONDS,
            };
            let taken = self
                .layout
                .movers
                .iter()
                .any(|other| other.sweeps_over(place.rect()));
            if taken {
                continue;
            }
            let mut layout = self.layout.clone();
            layout.movers.push(place);
            match layout.validate_geometry() {
                Ok(()) => {
                    self.layout = layout;
                    return Ok(Selection::Mover(self.layout.movers.len() - 1));
                }
                Err(refused) => error = refused,
            }
        }
        Err(error)
    }

    /// The size, speed and pause of platform `index`, if the room has it.
    pub fn mover_fields(&self, index: usize) -> Option<MoverFields> {
        let piece = self.layout.movers.get(index)?;
        Some(MoverFields {
            width: piece.rect.2,
            height: piece.rect.3,
            speed: piece.speed,
            pause_seconds: piece.pause_seconds,
        })
    }

    /// Where the canvas draws platform `index`'s path: from the center of its start to the
    /// rectangle at its far end.
    pub fn mover_path(&self, index: usize) -> Option<(Vec2, Rect)> {
        let piece = self.layout.movers.get(index)?;
        Some((piece.rect().center(), piece.far_rect()))
    }

    /// The text the canvas writes on a platform's marker.
    pub(crate) fn mover_label(&self, index: usize) -> Option<String> {
        let fields = self.mover_fields(index)?;
        Some(format!("{:.0}px/s", fields.speed))
    }

    /// Gives platform `index` the `fields`: a new size keeps the center line and the bottom edge
    /// at both ends. Refused, with the draft unchanged, when the layout would not be valid.
    pub fn set_mover_fields(&mut self, index: usize, fields: MoverFields) -> Result<(), String> {
        let mut layout = self.layout.clone();
        let piece = layout
            .movers
            .get_mut(index)
            .ok_or("missing moving platform")?;
        let old = piece.rect;
        piece.rect = resized(old, fields.width, fields.height);
        piece.to = (
            piece.to.0 + piece.rect.0 - old.0,
            piece.to.1 + piece.rect.1 - old.1,
        );
        piece.speed = fields.speed;
        piece.pause_seconds = fields.pause_seconds;
        layout.validate_geometry()?;
        self.layout = layout;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
