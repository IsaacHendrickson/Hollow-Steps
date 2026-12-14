//! Pure crumbling-platform editing for the room draft: add one beside the spawn, move it, change
//! its size and its two times. Every edit is checked with `RoomLayout::validate_geometry` on a
//! copy, so a refused edit leaves the draft as it was. Deleting is
//! `RoomDraft::delete(Selection::Crumble)`. `docs/puzzles.md`.
use macroquad::math::Vec2;

use crate::crumble::CrumblePlacement;
use crate::editor::{RoomDraft, RoomLayout, Selection};
use crate::editor_puzzle::resized;

/// What a new platform looks like; the author then edits each one's own numbers.
const NEW_SIZE: (f32, f32) = (64.0, 16.0);
const NEW_DELAY_SECONDS: f32 = 0.5;
const NEW_RESPAWN_SECONDS: f32 = 3.0;
/// Half the player's width, which a new platform keeps clear of the spawn point, plus a margin.
const SPAWN_CLEARANCE: f32 = 16.0 + 16.0;
/// How many places on each side of the spawn a new platform tries.
const PLACES: u16 = 12;

/// What the editor panel edits for one platform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrumbleFields {
    pub width: f32,
    pub height: f32,
    pub delay_seconds: f32,
    pub respawn_seconds: f32,
}

/// A time as the canvas writes it: one decimal, none when it is whole.
fn short(seconds: f32) -> String {
    let text = format!("{seconds:.1}");
    text.strip_suffix(".0").map(str::to_owned).unwrap_or(text)
}

impl RoomLayout {
    /// Moves platform `index` so its center is at `center`, kept inside the room.
    pub(crate) fn move_crumble(&mut self, index: usize, center: Vec2) -> Result<(), String> {
        if !center.is_finite() {
            return Err("position must be finite".into());
        }
        let room = self.rect();
        let piece = self
            .crumbles
            .get_mut(index)
            .ok_or("missing crumbling platform")?;
        let (_, _, w, h) = piece.rect;
        piece.rect = (
            (center.x - w / 2.0).max(room.x).min(room.right() - w),
            (center.y - h / 2.0).max(room.y).min(room.bottom() - h),
            w,
            h,
        );
        Ok(())
    }
}

impl RoomDraft {
    /// Adds a platform standing on the floor beside the spawn point, to its right, or to its
    /// left when the right side has no room, and returns its selection. Each new one goes next
    /// to the last instead of on top of it, so three presses make a row. Drag it where it
    /// belongs.
    pub fn add_crumble(&mut self) -> Result<Selection, String> {
        let (spawn_x, _) = self.layout.spawn;
        let (width, height) = NEW_SIZE;
        let top = self.layout.floor_y - height;
        let right = (0..PLACES).map(|k| spawn_x + SPAWN_CLEARANCE + f32::from(k) * width);
        let left = (0..PLACES).map(|k| spawn_x - SPAWN_CLEARANCE - f32::from(k + 1) * width);
        let mut error = "no room beside the spawn point for a crumbling platform".to_owned();
        for x in right.chain(left) {
            let place = CrumblePlacement {
                rect: (x, top, width, height),
                delay_seconds: NEW_DELAY_SECONDS,
                respawn_seconds: NEW_RESPAWN_SECONDS,
            };
            let taken = self
                .layout
                .crumbles
                .iter()
                .any(|other| crate::puzzle::overlaps(other.rect(), place.rect()));
            if taken {
                continue;
            }
            let mut layout = self.layout.clone();
            layout.crumbles.push(place);
            match layout.validate_geometry() {
                Ok(()) => {
                    self.layout = layout;
                    return Ok(Selection::Crumble(self.layout.crumbles.len() - 1));
                }
                Err(refused) => error = refused,
            }
        }
        Err(error)
    }

    /// The size and times of platform `index`, if the room has it.
    pub fn crumble_fields(&self, index: usize) -> Option<CrumbleFields> {
        let piece = self.layout.crumbles.get(index)?;
        Some(CrumbleFields {
            width: piece.rect.2,
            height: piece.rect.3,
            delay_seconds: piece.delay_seconds,
            respawn_seconds: piece.respawn_seconds,
        })
    }

    /// The text the canvas writes on a platform's marker: "0.5/3s" is gone after 0.5 s and back
    /// 3 s later.
    pub(crate) fn crumble_label(&self, index: usize) -> Option<String> {
        let fields = self.crumble_fields(index)?;
        Some(format!(
            "{}/{}s",
            short(fields.delay_seconds),
            short(fields.respawn_seconds)
        ))
    }

    /// Gives platform `index` the `fields`: a new size keeps the center line and the bottom edge.
    /// Refused, with the draft unchanged, when the layout would not be valid.
    pub fn set_crumble_fields(
        &mut self,
        index: usize,
        fields: CrumbleFields,
    ) -> Result<(), String> {
        let mut layout = self.layout.clone();
        let piece = layout
            .crumbles
            .get_mut(index)
            .ok_or("missing crumbling platform")?;
        piece.rect = resized(piece.rect, fields.width, fields.height);
        piece.delay_seconds = fields.delay_seconds;
        piece.respawn_seconds = fields.respawn_seconds;
        layout.validate_geometry()?;
        self.layout = layout;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
