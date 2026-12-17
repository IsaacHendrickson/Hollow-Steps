//! Read-only answers about what the player is doing, for its picture.

use super::Player;

impl Player {
    /// How far through the running dash, `0..1`; `None` when not dashing.
    pub fn dash_progress(&self) -> Option<f32> {
        progress(self.dash_remaining, self.config.dash_duration)
    }

    /// How far through the sword swing, `0..1`; `None` between swings.
    pub fn swing_progress(&self) -> Option<f32> {
        progress(
            self.attack.active_remaining(),
            self.config.melee.swing_seconds,
        )
    }

    /// Whether the player is sliding down a wall right now.
    pub fn is_wall_sliding(&self) -> bool {
        self.wall_sliding && !self.grounded && self.dash_remaining == 0.0
    }
}

fn progress(remaining: f32, total: f32) -> Option<f32> {
    (remaining > 0.0 && total > 0.0).then(|| (1.0 - remaining / total).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use macroquad::math::Vec2;

    use super::super::{PlayerConfig, PlayerInput, WorldBounds};
    use super::*;

    const BOUNDS: WorldBounds = WorldBounds::new(0.0, 960.0, 500.0);

    fn standing() -> Player {
        let config = PlayerConfig::default();
        let mut player = Player::new(Vec2::new(100.0, 500.0 - config.size.y / 2.0), config);
        player.update(PlayerInput::default(), 0.01, BOUNDS);
        player
    }

    #[test]
    fn a_swing_reports_how_far_through_it_is() {
        let mut player = standing();
        assert_eq!(player.swing_progress(), None);
        let attack = PlayerInput {
            attack_pressed: true,
            ..PlayerInput::default()
        };
        player.update(attack, 0.001, BOUNDS);
        let early = player.swing_progress().expect("swinging");
        player.update(PlayerInput::default(), 0.04, BOUNDS);
        let later = player.swing_progress().expect("still swinging");
        assert!(early < later && later < 1.0, "{early} then {later}");
        player.update(PlayerInput::default(), 10.0, BOUNDS);
        assert_eq!(player.swing_progress(), None);
    }

    #[test]
    fn standing_still_is_neither_a_dash_nor_a_wall_slide() {
        let player = standing();
        assert_eq!(player.dash_progress(), None);
        assert!(!player.is_wall_sliding());
    }
}
