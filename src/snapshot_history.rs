//! Undo and redo by snapshots, for the panels that keep a history apart from the room's: the
//! Upgrades and Charms panels (the whole edited list, `SnapshotHistory<T>`) and the Player panel
//! (`player_history`). A drag, from the mouse press to the release, is one step, and so is one
//! stretch of typing in a text box; every other edit (a click, a typed number, a Reset, New,
//! Delete, Add level) is one step.
//!
//! The keys reach a panel's history only while that panel has focus (the panel decides); the
//! room's history gets them otherwise. A list is reached through `Snapshots`, so a draft keeps
//! its own rules for what it holds.

use std::collections::VecDeque;

/// Most undo steps kept; the oldest are dropped first.
pub const HISTORY_LIMIT: usize = 100;

/// A draft whose edited list a history can read and replace.
pub trait Snapshots<T> {
    /// The list as it is now.
    fn snapshot(&self) -> &[T];
    /// Puts back a list that was this draft's once; it is held as it is.
    fn restore(&mut self, list: Vec<T>);
}

/// The undo and redo stacks over snapshots of type `S`.
#[derive(Debug)]
pub struct History<S> {
    undo: VecDeque<S>,
    redo: Vec<S>,
    /// The state as it was when a drag (or a stretch of typing) began, until it ends.
    gesture: Option<S>,
}

/// The history of a list that a `Snapshots` draft holds.
pub type SnapshotHistory<T> = History<Vec<T>>;

impl<S> Default for History<S> {
    fn default() -> Self {
        Self {
            undo: VecDeque::new(),
            redo: Vec::new(),
            gesture: None,
        }
    }
}

impl<S: PartialEq> History<S> {
    pub fn gesture_open(&self) -> bool {
        self.gesture.is_some()
    }

    /// How many steps undo can go back.
    pub fn undo_steps(&self) -> usize {
        self.undo.len()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// One edit just happened: `before` is how things were, `after` how they are. Does nothing
    /// if they are equal. A new edit clears redo. Ends an open drag first, so steps stay in
    /// order.
    pub fn record<A: ?Sized>(&mut self, before: S, after: &A)
    where
        S: PartialEq<A>,
    {
        if let Some(start) = self.gesture.take() {
            self.push_step(start, &before);
        }
        self.push_step(before, after);
    }

    fn push_step<A: ?Sized>(&mut self, before: S, after: &A)
    where
        S: PartialEq<A>,
    {
        if before != *after {
            self.redo.clear();
            self.push_undo(before);
        }
    }

    fn push_undo(&mut self, snapshot: S) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(snapshot);
    }

    /// A drag begins: remember `before` so the whole drag becomes one step. Ignored if a drag
    /// is already open.
    pub fn begin_gesture<A: ToOwned<Owned = S> + ?Sized>(&mut self, before: &A) {
        if self.gesture.is_none() {
            self.gesture = Some(before.to_owned());
        }
    }

    /// The drag ends. Records one step if anything changed meanwhile.
    pub fn end_gesture<A: ?Sized>(&mut self, after: &A)
    where
        S: PartialEq<A>,
    {
        if let Some(before) = self.gesture.take() {
            self.push_step(before, after);
        }
    }

    /// Called once per frame with the state before and after the panel drew. While `held` (a
    /// mouse button is down, or a text box has the keyboard) a change belongs to a gesture; a
    /// change with nothing held is a step of its own; a frame with no change and nothing held
    /// closes a gesture that was open.
    pub fn observe<A>(&mut self, before: S, after: &A, held: bool)
    where
        S: PartialEq<A> + ToOwned<Owned = S>,
        A: ?Sized,
    {
        if before == *after {
            if !held {
                self.end_gesture(after);
            }
        } else if held {
            self.begin_gesture(&before);
        } else {
            self.record(before, after);
        }
    }

    /// Takes the newest undo step, keeping `current` as a redo step. `None` if there is none;
    /// `current` is then not called.
    pub(crate) fn step_back(&mut self, current: impl FnOnce() -> S) -> Option<S> {
        let previous = self.undo.pop_back()?;
        self.redo.push(current());
        Some(previous)
    }

    /// The reverse of `step_back`.
    pub(crate) fn step_forward(&mut self, current: impl FnOnce() -> S) -> Option<S> {
        let next = self.redo.pop()?;
        self.push_undo(current());
        Some(next)
    }

    pub(crate) fn has_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

impl<T: Clone + PartialEq> History<Vec<T>> {
    pub fn can_undo(&self) -> bool {
        self.gesture.is_some() || !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        self.gesture.is_none() && self.has_redo()
    }

    /// Goes back one step; the list it replaces becomes a redo step. A drag or typing stretch
    /// still open is closed first, so it is what gets undone. `false` if there is nothing to
    /// undo.
    pub fn undo(&mut self, draft: &mut impl Snapshots<T>) -> bool {
        self.end_gesture(draft.snapshot());
        let previous = self.step_back(|| draft.snapshot().to_vec());
        previous.map(|list| draft.restore(list)).is_some()
    }

    /// The reverse of `undo`.
    pub fn redo(&mut self, draft: &mut impl Snapshots<T>) -> bool {
        self.end_gesture(draft.snapshot());
        let next = self.step_forward(|| draft.snapshot().to_vec());
        next.map(|list| draft.restore(list)).is_some()
    }
}

#[cfg(test)]
mod tests;
