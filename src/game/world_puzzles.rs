//! Puzzle pieces in play (`crate::puzzle`, `docs/puzzles.md`): what a run has broken and switched
//! on, kept apart from the rooms so that a room rebuilt from its file gets it back.
//!
//! A wall the nail broke, and a switch the nail turned on, stay that way for the rest of the run.
//! They are remembered by room and by the numbers of their rectangle, never by a place in a list
//! (the editor can reorder and delete pieces), the way `exit_lock::OpenedExits` remembers a
//! door. The editor's Save rebuilds a saved room from its file, and `restore_puzzles` then breaks
//! and switches on again what the run had; an entry that matches no piece any more (moved,
//! resized or deleted by the author) is forgotten. Nothing is written to disk, and the run reset
//! forgets everything. A wall that was hit but not yet broken is not remembered.
//!
//! A test room is a sandbox: its pieces start whole and off, nothing it does is remembered, and
//! ending it puts back the saved room with what the run had done to it.
use macroquad::math::Rect;

use super::GameState;
use crate::room::{Room, RoomId};

type Numbers = (f32, f32, f32, f32);

/// One piece, as its room file places it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    room: RoomId,
    rect: Numbers,
}

impl Spot {
    fn new(room: RoomId, rect: Rect) -> Self {
        Self {
            room,
            rect: (rect.x, rect.y, rect.w, rect.h),
        }
    }

    fn rect(&self) -> Rect {
        let (x, y, w, h) = self.rect;
        Rect::new(x, y, w, h)
    }
}

/// The walls broken during the run.
/// The pieces changed during the run (walls broken, or switches turned on), so that a room
/// rebuilt by an editor Save gets the change back.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Spots {
    spots: Vec<Spot>,
}

impl Spots {
    pub(super) fn record(&mut self, room: RoomId, rect: Rect) {
        self.spots.push(Spot::new(room, rect));
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.spots.len()
    }

    /// Applies `change` again to every piece remembered for `room`. A piece the rebuilt room no
    /// longer has there (`change` returns false) is forgotten.
    fn apply_to_rebuilt(&mut self, room: RoomId, mut change: impl FnMut(Rect) -> bool) {
        self.spots
            .retain(|spot| spot.room != room || change(spot.rect()));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Puzzles {
    pub(super) broken: Spots,
    pub(super) on: Spots,
}

impl Puzzles {
    /// Swing number `swing` is active with `hitbox` in `room`: walls take a hit and switches go
    /// on, and when `remember` is set (never in a test room) the walls that broke and the
    /// switches that went on are remembered. Returns what to tell the player, if a switch went on.
    pub(super) fn strike(
        &mut self,
        room: &mut Room,
        hitbox: Rect,
        swing: u64,
        remember: bool,
    ) -> Option<String> {
        let struck = room.puzzles.strike(hitbox, swing);
        if remember {
            for rect in &struck.broken {
                self.broken.record(room.id, *rect);
            }
            for (rect, _) in &struck.switched_on {
                self.on.record(room.id, *rect);
            }
        }
        struck
            .switched_on
            .first()
            .map(|(_, id)| format!("Switch {id} on"))
    }
}

impl GameState {
    /// The rooms `ids` were just rebuilt from their files: breaks and switches on again what the
    /// run had broken and switched on in them.
    pub(super) fn restore_puzzles(&mut self, ids: &[RoomId]) {
        for room in self.rooms.iter_mut().filter(|room| ids.contains(&room.id)) {
            let puzzles = &mut room.puzzles;
            self.puzzles
                .broken
                .apply_to_rebuilt(room.id, |rect| puzzles.break_at(rect));
            self.puzzles
                .on
                .apply_to_rebuilt(room.id, |rect| puzzles.switch_on_at(rect));
        }
    }
}

#[cfg(test)]
mod tests;
