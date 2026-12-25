//! Short screen and movement effects that only change the picture: dash afterimages and the
//! hurt edge. Pure timers; `scene_actors` and `screen_juice` draw them. Gameplay never reads
//! any of it.

use macroquad::math::Vec2;

/// Time between two afterimages of a dash, and how long each one lasts, in seconds.
pub const GHOST_EVERY: f32 = 0.04;
pub const GHOST_SECONDS: f32 = 0.2;
const GHOST_ALPHA: f32 = 0.45;
/// How long the screen edge stays red after a hit, in seconds, and how opaque it starts.
pub const HURT_SECONDS: f32 = 0.35;
const HURT_ALPHA: f32 = 0.55;

fn step_of(dt: f32) -> f32 {
    if dt.is_finite() {
        dt.max(0.0)
    } else {
        0.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost {
    pub feet: Vec2,
    pub facing_left: bool,
    age: f32,
}

impl Ghost {
    pub fn alpha(&self) -> f32 {
        GHOST_ALPHA * (1.0 - self.age / GHOST_SECONDS).clamp(0.0, 1.0)
    }
}

/// The pictures a dash leaves behind it.
#[derive(Clone, Debug, Default)]
pub struct Ghosts {
    live: Vec<Ghost>,
    wait: f32,
}

impl Ghosts {
    pub fn live(&self) -> &[Ghost] {
        &self.live
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// One game step; `dashing` is where the player is and faces while a dash runs.
    pub fn tick(&mut self, dashing: Option<(Vec2, bool)>, dt: f32) {
        let dt = step_of(dt);
        for ghost in &mut self.live {
            ghost.age += dt;
        }
        self.live.retain(|ghost| ghost.age < GHOST_SECONDS);
        let Some((feet, facing_left)) = dashing else {
            self.wait = 0.0;
            return;
        };
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = GHOST_EVERY;
            self.live.push(Ghost {
                feet,
                facing_left,
                age: 0.0,
            });
        }
    }
}

/// The red edge after the player is hurt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HurtEdge {
    left: f32,
}

impl HurtEdge {
    pub fn hit(&mut self) {
        self.left = HURT_SECONDS;
    }

    pub fn clear(&mut self) {
        self.left = 0.0;
    }

    pub fn tick(&mut self, dt: f32) {
        self.left = (self.left - step_of(dt)).max(0.0);
    }

    /// Opacity of the edge now; 0 when there is nothing to draw.
    pub fn alpha(&self) -> f32 {
        HURT_ALPHA * self.left / HURT_SECONDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dash_leaves_afterimages_that_fade_out() {
        let mut ghosts = Ghosts::default();
        for _ in 0..24 {
            ghosts.tick(Some((Vec2::ZERO, false)), 1.0 / 120.0);
        }
        assert!((4..=6).contains(&ghosts.live().len()), "{ghosts:?}");
        ghosts.tick(None, GHOST_SECONDS);
        assert!(ghosts.live().is_empty());
    }

    #[test]
    fn no_dash_and_no_hit_show_nothing() {
        let mut ghosts = Ghosts::default();
        ghosts.tick(None, 1.0);
        assert!(ghosts.live().is_empty());
        let mut edge = HurtEdge::default();
        assert_eq!(edge.alpha(), 0.0);
        edge.hit();
        assert!(edge.alpha() > 0.0);
        edge.tick(f32::NAN);
        assert!(edge.alpha() > 0.0);
        edge.tick(10.0);
        assert_eq!(edge.alpha(), 0.0);
    }
}
