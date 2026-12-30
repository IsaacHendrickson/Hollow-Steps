//! Undo and redo for the Player panel, by snapshots, apart from the room's own history.
//!
//! A snapshot holds what the panel edits: the stat numbers (`player.ron`), the vitals numbers
//! (`vitals.ron`: mana per kill, healing and the trailing bar), the look
//! (`player_body.ron`) and the look's body template (the Parts and motion values, a shared
//! `Arc`, so a snapshot is cheap). Pose files are not in it. A drag, from the mouse press to
//! the release, is one step; every other edit (a click, a typed number, a Reset) is one step.
//!
//! The room's `editor_history` is untouched: the keys reach this history only while the Player
//! panel has focus (`player_panel`), and the room's history gets them otherwise.

use std::sync::Arc;

use crate::body::BodyTemplate;
use crate::editor::EditorSession;
use crate::player_body::PlayerLook;
use crate::snapshot_history::History;
use crate::tuning::TuningConfig;
use crate::vitals::VitalsConfig;

pub use crate::snapshot_history::HISTORY_LIMIT;

/// What the Player panel edits, at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerSnapshot {
    stats: TuningConfig,
    vitals: VitalsConfig,
    look: PlayerLook,
    /// The look's body template, by name, when the editor has it.
    template: Option<(String, Arc<BodyTemplate>)>,
}

impl PlayerSnapshot {
    pub fn capture(session: &EditorSession) -> Self {
        let look = session.look.edited().clone();
        let name = &look.visual.template;
        Self {
            stats: *session.player.edited(),
            vitals: *session.player.edited_vitals(),
            template: session
                .content
                .bodies
                .get(name)
                .map(|template| (name.clone(), Arc::clone(template))),
            look,
        }
    }

    /// Puts these values back into the session. A template that differs from the one the
    /// editor holds marks the editor unsaved, since the editor's Save is what writes it.
    pub fn restore(&self, session: &mut EditorSession) {
        // The numbers were in range when captured, so this cannot refuse them.
        let _ = session.player.set_edited(self.stats);
        let _ = session.player.set_edited_vitals(self.vitals);
        session.look.restore_edited(self.look.clone());
        if let Some((name, template)) = &self.template {
            if session.content.bodies.get(name) != Some(template) {
                session
                    .content
                    .bodies
                    .insert(name.clone(), Arc::clone(template));
                session.dirty = true;
            }
        }
    }
}

pub type PlayerHistory = History<PlayerSnapshot>;

impl History<PlayerSnapshot> {
    /// Undo and redo are unavailable while a drag is in progress.
    pub fn can_undo(&self) -> bool {
        !self.gesture_open() && self.undo_steps() > 0
    }

    pub fn can_redo(&self) -> bool {
        !self.gesture_open() && self.has_redo()
    }

    /// Goes back one step; the values it replaces become a redo step. `false` if there is
    /// nothing to undo or a drag is open.
    pub fn undo(&mut self, session: &mut EditorSession) -> bool {
        if self.gesture_open() {
            return false;
        }
        let previous = self.step_back(|| PlayerSnapshot::capture(session));
        previous.map(|values| values.restore(session)).is_some()
    }

    /// The reverse of `undo`.
    pub fn redo(&mut self, session: &mut EditorSession) -> bool {
        if self.gesture_open() {
            return false;
        }
        let next = self.step_forward(|| PlayerSnapshot::capture(session));
        next.map(|values| values.restore(session)).is_some()
    }
}
