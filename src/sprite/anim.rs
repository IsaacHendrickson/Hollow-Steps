//! Which animation and frame an actor shows, from what the game says it is doing. Pure.

use crate::combat::StrikeDirection;
use crate::sprite::{Clip, SheetMeta};

/// What an enemy or boss is doing, as far as its picture is concerned.
#[derive(Clone, Copy, Debug, Default)]
pub struct Creature<'a> {
    /// How far through dying, `0..1`; `None` while alive.
    pub death: Option<f32>,
    pub hurt: bool,
    /// The body's pose and how long it has been held, in seconds.
    pub pose: Option<(&'a str, f32)>,
    /// A zero-length strike pose that was just played, and the seconds since.
    pub echo: Option<(&'a str, f32)>,
    /// An attack is being warned.
    pub warning: bool,
    pub moving: bool,
    /// Free-running seconds for the idle and move loops.
    pub clock: f32,
}

/// The clip and frame to draw. Earlier rules win: dying, hurt, the pose held, a strike just
/// played, a warning without a pose of its own, moving, idle. A pose the sheet has no
/// animation for falls through, and `None` means the sheet has nothing to show.
pub fn creature<'m>(meta: &'m SheetMeta, state: &Creature) -> Option<(&'m Clip, usize)> {
    let clip = |name: &str| meta.animations.get(name);
    let at = |clip: &'m Clip, age: f32| (clip, clip.frame_at(age));
    if let (Some(progress), Some(death)) = (state.death, clip("death")) {
        return Some((death, death.frame_at_progress(progress)));
    }
    if state.hurt {
        if let Some(hurt) = clip("hurt") {
            return Some(at(hurt, 0.0));
        }
    }
    if let Some((name, age)) = state.pose {
        if let Some(pose) = clip(name) {
            return Some(at(pose, age));
        }
    }
    if let Some((name, age)) = state.echo {
        if let Some(strike) = clip(name).filter(|strike| age < strike.seconds()) {
            return Some(at(strike, age));
        }
    }
    if state.warning {
        if let Some(windup) = clip("windup") {
            return Some(at(windup, state.clock));
        }
    }
    if state.moving {
        if let Some(walk) = clip("move") {
            return Some(at(walk, state.clock));
        }
    }
    clip("idle")
        .or_else(|| meta.animations.values().next())
        .map(|idle| at(idle, state.clock))
}

/// How long the hurt picture holds after the player is hit.
pub const HERO_HURT_SECONDS: f32 = 0.15;

/// What the player is doing, as far as the picture is concerned.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hero {
    /// Health as it is now; a drop since the last tick is a hit.
    pub health: u16,
    /// The swing under way: its direction and how far through it, `0..1`.
    pub swing: Option<(StrikeDirection, f32)>,
    /// How far through the dash, `0..1`.
    pub dash: Option<f32>,
    pub healing: bool,
    pub wall_slide: bool,
    pub grounded: bool,
    pub rising: bool,
    pub running: bool,
}

/// Remembers which clip the player is in and for how long.
#[derive(Clone, Debug, Default)]
pub struct HeroAnimator {
    clip: &'static str,
    age: f32,
    /// Set for clips timed by gameplay (swing, dash) instead of by their frame times.
    progress: Option<f32>,
    hurt_left: f32,
    health: u16,
}

impl HeroAnimator {
    /// Advances by one game step.
    pub fn tick(&mut self, hero: &Hero, dt: f32) {
        self.hurt_left = (self.hurt_left - dt).max(0.0);
        if hero.health < self.health {
            self.hurt_left = HERO_HURT_SECONDS;
        }
        self.health = hero.health;
        let (clip, progress) = self.choose(hero);
        if clip == self.clip {
            self.age += dt;
        } else {
            self.clip = clip;
            self.age = 0.0;
        }
        self.progress = progress;
    }

    fn choose(&self, hero: &Hero) -> (&'static str, Option<f32>) {
        if self.hurt_left > 0.0 {
            return ("hurt", None);
        }
        if let Some((direction, progress)) = hero.swing {
            let name = match direction {
                StrikeDirection::Forward => "attack_forward",
                StrikeDirection::Up => "attack_up",
                StrikeDirection::Down => "attack_down",
            };
            return (name, Some(progress));
        }
        if let Some(progress) = hero.dash {
            return ("dash", Some(progress));
        }
        let name = match hero {
            Hero { healing: true, .. } => "heal",
            Hero {
                wall_slide: true, ..
            } => "wall_slide",
            Hero {
                grounded: false,
                rising: true,
                ..
            } => "jump",
            Hero {
                grounded: false, ..
            } => "fall",
            Hero { running: true, .. } => "run",
            _ => "idle",
        };
        (name, None)
    }

    /// The clip and frame to draw from the player's sheet.
    pub fn frame<'m>(&self, meta: &'m SheetMeta) -> Option<(&'m Clip, usize)> {
        let clip = meta
            .animations
            .get(self.clip)
            .or_else(|| meta.animations.get("idle"))?;
        let frame = match self.progress {
            Some(progress) => clip.frame_at_progress(progress),
            None => clip.frame_at(self.age),
        };
        Some((clip, frame))
    }

    /// The name of the clip being shown.
    pub fn clip(&self) -> &'static str {
        self.clip
    }
}

#[cfg(test)]
mod tests;
