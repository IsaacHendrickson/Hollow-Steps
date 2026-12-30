//! Undo and redo for the Charms panel: a `SnapshotHistory` of the edited charm list, apart from
//! the room's own history and the Player panel's.
//!
//! The keys reach this history only while the Charms panel has focus (`charm_panel`); the room's
//! history gets them otherwise.

use crate::charm_editor::CharmDraft;
use crate::charms::Charm;
use crate::snapshot_history::{SnapshotHistory, Snapshots};

pub use crate::snapshot_history::HISTORY_LIMIT;

pub type CharmHistory = SnapshotHistory<Charm>;

impl Snapshots<Charm> for CharmDraft {
    fn snapshot(&self) -> &[Charm] {
        self.edited()
    }

    fn restore(&mut self, list: Vec<Charm>) {
        self.set_edited(list);
    }
}

#[cfg(test)]
mod tests;
