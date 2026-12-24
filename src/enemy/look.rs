//! Read-only answers about an enemy, for its picture.

use super::Enemy;

impl Enemy {
    /// Whether the last update moved it sideways.
    pub fn is_moving(&self) -> bool {
        self.moving
    }
}
