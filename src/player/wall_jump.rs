//! The wall slide and kick of `Ability::WallJump`.
//!
//! In the air, a wall is anything a sideways move would stop at: a solid, or the room's left or
//! right edge (as `terrain::Contacts::wall` has it). Holding toward a wall the body touches caps
//! the fall at `PlayerConfig::wall_slide_speed`. A jump press beside a wall (a fresh press or the
//! buffered one, held toward the wall or not) kicks: up at `wall_jump_speed_y`, away from the
//! wall at `wall_jump_speed_x`, and for `wall_jump_lock_seconds` the held direction is ignored.
//! A ground or coyote jump takes the press first, and a kick takes it before the air jump of
//! Double Jump. A kick refills neither the air jump nor the air dash. Nothing here happens during
//! a dash, and a dash or a landing ends the lock.
use macroquad::math::Vec2;

use super::{Player, WorldBounds};
use crate::ability::Ability;
use crate::events::GameEvent;
use crate::terrain::Terrain;

/// How far from the body's side a wall still counts as touched. A move that a wall stops leaves
/// the body flush against it, so this only has to be more than rounding.
const WALL_REACH: f32 = 0.5;

impl Player {
    /// Kicks off the wall the body touches when a jump press is waiting and the ground jump has
    /// not taken it. Returns whether it did.
    pub(super) fn try_wall_jump(
        &mut self,
        move_axis: f32,
        bounds: WorldBounds,
        terrain: &Terrain,
    ) -> bool {
        let waiting = self.abilities.has(Ability::WallJump)
            && !self.grounded
            && self.coyote_remaining == 0.0
            && self.jump_buffer_remaining > 0.0;
        if !waiting {
            return false;
        }
        let Some(side) = self.wall_beside(move_axis, bounds, terrain) else {
            return false;
        };
        self.facing = -side;
        self.velocity = Vec2::new(
            self.facing * self.config.wall_jump_speed_x,
            -self.config.wall_jump_speed_y,
        );
        self.wall_lock_remaining = self.config.wall_jump_lock_seconds.max(0.0);
        self.jump_buffer_remaining = 0.0;
        self.events.push(GameEvent::PlayerJumped);
        true
    }

    /// The horizontal distance of `seconds` of ordinary movement, leaving `velocity.x` at the
    /// speed it ends with. While a kick's lock lasts the player goes on the way it faces (away
    /// from the wall) whatever is held; a step longer than what is left of the lock follows the
    /// input for the rest.
    pub(super) fn horizontal_travel(&mut self, move_axis: f32, seconds: f32) -> f32 {
        let steered = move_axis * self.config.move_speed;
        if self.wall_lock_remaining == 0.0 {
            self.velocity.x = steered;
            return steered * seconds;
        }
        let kick = self.facing * self.config.wall_jump_speed_x;
        let locked = seconds.min(self.wall_lock_remaining);
        self.wall_lock_remaining -= locked;
        if self.wall_lock_remaining < f32::EPSILON {
            self.wall_lock_remaining = 0.0;
        }
        self.velocity.x = if self.wall_lock_remaining > 0.0 {
            kick
        } else {
            steered
        };
        kick * locked + steered * (seconds - locked)
    }

    /// Caps the fall while the player, in the air, holds toward a wall it touches.
    pub(super) fn wall_slide(&mut self, move_axis: f32, bounds: WorldBounds, terrain: &Terrain) {
        let sliding = move_axis != 0.0
            && !self.grounded
            && self.abilities.has(Ability::WallJump)
            && self.wall_on(move_axis.signum(), bounds, terrain);
        if sliding {
            self.velocity.y = self.velocity.y.min(self.config.wall_slide_speed.max(0.0));
            self.wall_sliding = self.velocity.y > 0.0;
        }
    }

    /// The side (-1.0 left, 1.0 right) the body touches a wall on. With a wall on both sides the
    /// held one wins, else the one faced, so a mirrored room picks the mirrored wall.
    fn wall_beside(&self, move_axis: f32, bounds: WorldBounds, terrain: &Terrain) -> Option<f32> {
        let first = if move_axis != 0.0 {
            move_axis.signum()
        } else {
            self.facing
        };
        [first, -first]
            .into_iter()
            .find(|side| self.wall_on(*side, bounds, terrain))
    }

    fn wall_on(&self, side: f32, bounds: WorldBounds, terrain: &Terrain) -> bool {
        let reached = self.position + Vec2::new(side * WALL_REACH, 0.0);
        let half_width = self.config.size.x / 2.0;
        reached.x - half_width < bounds.left
            || reached.x + half_width > bounds.right
            || terrain.overlaps_body(reached, self.config.size)
    }
}
