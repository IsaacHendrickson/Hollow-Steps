//! What a moving platform does to the player (`crate::moving`): it moves them, and nothing else.
//! A ride adds nothing to the velocity, so a jump off a platform is the player's own jump.
use macroquad::math::Vec2;

use super::Player;

impl Player {
    /// A moving platform carried or pushed the player to `position`. Pushed down while rising,
    /// they stop rising, as under a ceiling.
    pub(crate) fn moved_by_platform(&mut self, position: Vec2) {
        if position.y > self.position.y {
            self.velocity.y = self.velocity.y.max(0.0);
        }
        self.position = position;
    }
}
