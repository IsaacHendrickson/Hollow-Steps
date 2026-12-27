//! The short hints of the HUD: each shows only while it would help and is gone for the rest of
//! the launch once the player has done what it says. Pure; `hud` draws the line.

use crate::keybinds::{key_label, Action, Keybinds, Slot};
use crate::player::PlayerInput;

/// What the hints are decided from, each tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Situation {
    pub input: PlayerInput,
    /// A living enemy or boss is within `ENEMY_NEAR`.
    pub enemy_near: bool,
    /// Health is at half or less and there is mana to turn into health.
    pub should_heal: bool,
}

/// How close, in world pixels, an enemy has to be for the attack hint.
pub const ENEMY_NEAR: f32 = 220.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Prompts {
    moved: bool,
    jumped: bool,
    attacked: bool,
    healed: bool,
    now: Situation,
}

impl Prompts {
    pub fn update(&mut self, situation: Situation) {
        let input = situation.input;
        self.moved |= input.move_axis != 0.0;
        self.jumped |= input.jump_pressed;
        self.attacked |= input.attack_pressed;
        self.healed |= input.heal_held && situation.should_heal;
        self.now = situation;
    }

    /// The hint to show with the player's own keys, the most urgent first.
    pub fn line(&self, binds: &Keybinds) -> Option<String> {
        let key = |action| key_label(binds.key(action, Slot::Primary));
        if self.now.should_heal && !self.healed {
            Some(format!("Hold {} to heal", key(Action::Heal)))
        } else if self.now.enemy_near && !self.attacked {
            Some(format!("{} to attack", key(Action::Attack)))
        } else if !self.moved {
            let (left, right) = (key(Action::MoveLeft), key(Action::MoveRight));
            Some(format!("{left} / {right} to move"))
        } else if !self.jumped {
            Some(format!("{} to jump", key(Action::Jump)))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(prompts: &Prompts) -> String {
        prompts.line(&Keybinds::default()).unwrap_or_default()
    }

    fn pressed(input: PlayerInput) -> Situation {
        Situation {
            input,
            ..Situation::default()
        }
    }

    #[test]
    fn moving_and_jumping_are_taught_once_each() {
        let mut prompts = Prompts::default();
        assert!(line(&prompts).ends_with("to move"));
        prompts.update(pressed(PlayerInput {
            move_axis: 1.0,
            ..PlayerInput::default()
        }));
        assert!(line(&prompts).ends_with("to jump"));
        prompts.update(pressed(PlayerInput {
            jump_pressed: true,
            ..PlayerInput::default()
        }));
        prompts.update(Situation::default());
        assert_eq!(prompts.line(&Keybinds::default()), None);
    }

    #[test]
    fn attack_shows_only_near_an_enemy_and_never_after_a_swing() {
        let mut prompts = Prompts::default();
        let near = Situation {
            enemy_near: true,
            ..Situation::default()
        };
        prompts.update(near);
        assert!(line(&prompts).ends_with("to attack"));
        prompts.update(Situation::default());
        assert!(!line(&prompts).ends_with("to attack"));
        prompts.update(pressed(PlayerInput {
            attack_pressed: true,
            ..PlayerInput::default()
        }));
        prompts.update(near);
        assert!(!line(&prompts).ends_with("to attack"));
    }

    #[test]
    fn healing_comes_first_and_holding_the_key_when_full_does_not_use_it_up() {
        let mut prompts = Prompts::default();
        let held = PlayerInput {
            heal_held: true,
            ..PlayerInput::default()
        };
        prompts.update(pressed(held));
        let hurt = Situation {
            should_heal: true,
            enemy_near: true,
            ..Situation::default()
        };
        prompts.update(hurt);
        assert!(line(&prompts).ends_with("to heal"));
        prompts.update(Situation {
            input: held,
            ..hurt
        });
        assert!(!line(&prompts).ends_with("to heal"));
    }
}
