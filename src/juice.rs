//! Short screen and movement effects that only change the picture: dash afterimages, the hurt
//! edge, the fade into a room, the name card and the pause before a result panel. Pure timers;
//! `scene_actors` and `screen_juice` draw them. Gameplay never reads any of it.

use macroquad::math::Vec2;

/// Time between two afterimages of a dash, and how long each one lasts, in seconds.
pub const GHOST_EVERY: f32 = 0.04;
pub const GHOST_SECONDS: f32 = 0.2;
const GHOST_ALPHA: f32 = 0.45;
/// How long the screen edge stays red after a hit, in seconds, and how opaque it starts.
pub const HURT_SECONDS: f32 = 0.35;
const HURT_ALPHA: f32 = 0.55;

/// How long a room takes to fade in from black.
pub const FADE_SECONDS: f32 = 0.25;
/// How long a name card shows, and how long it takes to fade in and out.
pub const CARD_SECONDS: f32 = 2.2;
const CARD_RAMP: f32 = 0.3;
/// How long the death or victory moment plays before the result panel covers it.
pub const MOMENT_SECONDS: f32 = 0.9;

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

/// The new room coming out of black. It never delays the room itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoomFade {
    left: f32,
}

impl RoomFade {
    pub fn start(&mut self) {
        self.left = FADE_SECONDS;
    }

    pub fn tick(&mut self, dt: f32) {
        self.left = (self.left - step_of(dt)).max(0.0);
    }

    /// Opacity of the black over the world.
    pub fn alpha(&self) -> f32 {
        self.left / FADE_SECONDS
    }
}

/// A line of text that fades in, holds and fades out: a boss's name, or its fall.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NameCard {
    text: String,
    age: f32,
}

impl NameCard {
    pub fn show(&mut self, text: String) {
        self.text = text;
        self.age = 0.0;
    }

    pub fn clear(&mut self) {
        self.text.clear();
    }

    pub fn tick(&mut self, dt: f32) {
        self.age += step_of(dt);
    }

    /// The text and its opacity, while it shows.
    pub fn shown(&self) -> Option<(&str, f32)> {
        if self.text.is_empty() || self.age >= CARD_SECONDS {
            return None;
        }
        let ramp = self.age.min(CARD_SECONDS - self.age) / CARD_RAMP;
        Some((&self.text, ramp.clamp(0.0, 1.0)))
    }
}

/// The moment between a run ending and its result panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub won: bool,
    /// Where in the world it happened.
    pub at: Vec2,
    age: f32,
}

impl Moment {
    pub fn new(won: bool, at: Vec2) -> Self {
        Self { won, at, age: 0.0 }
    }

    pub fn tick(&mut self, dt: f32) {
        self.age += step_of(dt);
    }

    /// From 0 to 1 through the moment.
    pub fn progress(&self) -> f32 {
        (self.age / MOMENT_SECONDS).min(1.0)
    }

    pub fn panel_ready(&self) -> bool {
        self.age >= MOMENT_SECONDS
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

    #[test]
    fn a_room_fades_in_and_a_card_comes_and_goes() {
        let mut fade = RoomFade::default();
        assert_eq!(fade.alpha(), 0.0);
        fade.start();
        assert_eq!(fade.alpha(), 1.0);
        fade.tick(1.0);
        assert_eq!(fade.alpha(), 0.0);
        let mut card = NameCard::default();
        assert_eq!(card.shown(), None);
        card.show("Warden".into());
        card.tick(CARD_SECONDS / 2.0);
        assert_eq!(card.shown(), Some(("Warden", 1.0)));
        card.tick(CARD_SECONDS);
        assert_eq!(card.shown(), None);
    }

    #[test]
    fn the_panel_waits_for_the_moment() {
        let mut moment = Moment::new(false, Vec2::ZERO);
        moment.tick(-5.0);
        assert!(!moment.panel_ready());
        moment.tick(MOMENT_SECONDS);
        assert!(moment.panel_ready());
        assert_eq!(moment.progress(), 1.0);
    }
}
