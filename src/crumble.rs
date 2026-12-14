//! Crumbling platforms: solid until the player has stood on them for a moment, then gone for a
//! while, then back. Here: how a room file stores them (`CrumblePlacement`, in
//! `RoomLayout::crumbles`), how the layout checks them, and the live pieces of a room being
//! played (`RoomCrumbles`, held by `puzzle::RoomPuzzles` so they collide the way the other
//! pieces do). The rule is in `docs/puzzles.md`.
//!
//! The live state is never written to the layout, and everything advances by the `delta_seconds`
//! given, so it is deterministic on the fixed step.
use macroquad::math::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::editor::RoomLayout;
use crate::puzzle::{check_rect, overlaps};
use crate::terrain::rests_on;

/// The shortest and longest time between the first stand and the drop, in seconds.
pub const MIN_DELAY_SECONDS: f32 = 0.1;
pub const MAX_DELAY_SECONDS: f32 = 3.0;
/// The shortest and longest time a platform stays gone, in seconds. It always comes back.
pub const MIN_RESPAWN_SECONDS: f32 = 0.5;
pub const MAX_RESPAWN_SECONDS: f32 = 10.0;

/// A timer with this little left has run out: far more than the rounding of a thousand fixed
/// ticks, far less than one tick, so a whole number of ticks stays a whole number.
const RUN_OUT: f32 = 0.001;
/// The player's body, which the room's spawn must keep clear of.
const PLAYER_BODY: Vec2 = Vec2::new(32.0, 48.0);

/// One crumbling platform in a room file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CrumblePlacement {
    /// `(x, y, width, height)` in room coordinates, like a solid.
    pub rect: (f32, f32, f32, f32),
    /// Seconds from the first stand on its top until it goes.
    pub delay_seconds: f32,
    /// Seconds it stays gone.
    pub respawn_seconds: f32,
}

impl CrumblePlacement {
    pub fn rect(&self) -> Rect {
        let (x, y, w, h) = self.rect;
        Rect::new(x, y, w, h)
    }
}

/// Where a platform of the room being played is in its cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrumblePhase {
    /// Solid, waiting to be stood on.
    Ready,
    /// Stood on: solid for `left` seconds more, whether or not the player stays.
    Counting { left: f32 },
    /// Not solid for `left` seconds more. At 0 it only waits for the player to be out of the
    /// space it takes, so it never comes back around them.
    Gone { left: f32 },
}

/// A crumbling platform of the room being played.
#[derive(Clone, Debug, PartialEq)]
pub struct Crumble {
    pub rect: Rect,
    pub delay_seconds: f32,
    pub respawn_seconds: f32,
    phase: CrumblePhase,
}

impl Crumble {
    pub fn phase(&self) -> CrumblePhase {
        self.phase
    }

    pub fn is_solid(&self) -> bool {
        !matches!(self.phase, CrumblePhase::Gone { .. })
    }

    /// How far through its countdown it is, 0 to 1; `None` when it is not counting down.
    pub fn countdown(&self) -> Option<f32> {
        match self.phase {
            CrumblePhase::Counting { left } => {
                Some((1.0 - left / self.delay_seconds).clamp(0.0, 1.0))
            }
            _ => None,
        }
    }

    /// One step of its own timers, then the trigger: `body` is the player's after its move.
    fn tick(&mut self, delta_seconds: f32, body: Rect) {
        match self.phase {
            CrumblePhase::Ready => {}
            CrumblePhase::Counting { left } => {
                let left = left - delta_seconds;
                self.phase = if left <= RUN_OUT {
                    CrumblePhase::Gone {
                        left: self.respawn_seconds,
                    }
                } else {
                    CrumblePhase::Counting { left }
                };
            }
            CrumblePhase::Gone { left } => {
                let left = (left - delta_seconds).max(0.0);
                self.phase = if left <= RUN_OUT && !overlaps(self.rect, body) {
                    CrumblePhase::Ready
                } else {
                    CrumblePhase::Gone { left }
                };
            }
        }
        if self.phase == CrumblePhase::Ready && rests_on(&body, &self.rect) {
            self.phase = CrumblePhase::Counting {
                left: self.delay_seconds,
            };
        }
    }
}

/// The crumbling platforms of the room being played, in file order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomCrumbles {
    pieces: Vec<Crumble>,
}

impl RoomCrumbles {
    /// Every platform as placed: solid and ready.
    pub fn from_placements(placements: &[CrumblePlacement]) -> Self {
        Self {
            pieces: placements
                .iter()
                .map(|placement| Crumble {
                    rect: placement.rect(),
                    delay_seconds: placement.delay_seconds,
                    respawn_seconds: placement.respawn_seconds,
                    phase: CrumblePhase::Ready,
                })
                .collect(),
        }
    }

    /// What the file said, whatever play has done.
    pub fn placements(&self) -> Vec<CrumblePlacement> {
        self.pieces
            .iter()
            .map(|piece| CrumblePlacement {
                rect: (piece.rect.x, piece.rect.y, piece.rect.w, piece.rect.h),
                delay_seconds: piece.delay_seconds,
                respawn_seconds: piece.respawn_seconds,
            })
            .collect()
    }

    pub fn pieces(&self) -> &[Crumble] {
        &self.pieces
    }

    /// The platforms that are solid now.
    pub fn standing(&self) -> impl Iterator<Item = Rect> + '_ {
        self.pieces
            .iter()
            .filter(|piece| piece.is_solid())
            .map(|piece| piece.rect)
    }

    /// One tick, after the player (a body of `size` centered at `center`) has moved. A platform
    /// it now stands on starts counting down. One tick takes a platform at most one phase on,
    /// however large `delta_seconds` is; a delta that is not finite or below 0 counts as 0.
    pub fn tick(&mut self, delta_seconds: f32, center: Vec2, size: Vec2) {
        let delta_seconds = if delta_seconds.is_finite() {
            delta_seconds.max(0.0)
        } else {
            0.0
        };
        let body = body_at(center, size);
        for piece in &mut self.pieces {
            piece.tick(delta_seconds, body);
        }
    }

    /// Every platform solid and ready again (the room is entered).
    pub fn reset(&mut self) {
        for piece in &mut self.pieces {
            piece.phase = CrumblePhase::Ready;
        }
    }
}

fn body_at(center: Vec2, size: Vec2) -> Rect {
    Rect::new(
        center.x - size.x / 2.0,
        center.y - size.y / 2.0,
        size.x,
        size.y,
    )
}

impl RoomLayout {
    /// Every crumbling platform has a valid rectangle and times, and overlaps neither the spawn
    /// nor anything solid: the floor, the terrain, a breakable wall or a barrier. Platforms may
    /// overlap each other, like the other pieces. Other rooms' arrivals are checked by
    /// `validate_arrival`.
    pub(crate) fn validate_crumbles(&self) -> Result<(), String> {
        const LABEL: &str = "crumbling platform";
        let room = self.rect();
        let spawn = body_at(self.spawn.into(), PLAYER_BODY);
        let floor = Rect::new(
            room.x,
            self.floor_y,
            room.w,
            (room.bottom() - self.floor_y).max(0.0),
        );
        for (index, crumble) in self.crumbles.iter().enumerate() {
            check_rect(LABEL, index, crumble.rect, room)?;
            let delays = MIN_DELAY_SECONDS..=MAX_DELAY_SECONDS;
            if !delays.contains(&crumble.delay_seconds) {
                return Err(format!(
                    "{LABEL} {index} delay must be between {MIN_DELAY_SECONDS} and \
                     {MAX_DELAY_SECONDS} seconds"
                ));
            }
            let respawns = MIN_RESPAWN_SECONDS..=MAX_RESPAWN_SECONDS;
            if !respawns.contains(&crumble.respawn_seconds) {
                return Err(format!(
                    "{LABEL} {index} respawn must be between {MIN_RESPAWN_SECONDS} and \
                     {MAX_RESPAWN_SECONDS} seconds"
                ));
            }
            let rect = crumble.rect();
            if overlaps(rect, spawn) {
                return Err(format!("spawn must not be inside {LABEL} {index}"));
            }
            if overlaps(rect, floor) {
                return Err(format!("{LABEL} {index} must not overlap the floor"));
            }
            let terrain = self
                .terrain
                .iter()
                .map(|&(x, y, w, h)| ("terrain", Rect::new(x, y, w, h)));
            let walls = self
                .breakables
                .iter()
                .map(|wall| ("a breakable wall", wall.rect()));
            let barriers = self.barriers.iter().map(|bars| ("a barrier", bars.rect()));
            let mut solids = terrain.chain(walls).chain(barriers);
            if let Some((what, _)) = solids.find(|(_, solid)| overlaps(rect, *solid)) {
                return Err(format!("{LABEL} {index} must not overlap {what}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
