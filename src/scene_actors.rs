//! Draws the characters and their shots and swings: the sprite sheet a body names, or its
//! shapes without one.

use hollow_steps::assets;
use hollow_steps::body::BodyInstance;
use hollow_steps::boss_special::BossSpecials;
use hollow_steps::combat::StrikeDirection;
use hollow_steps::danger_look::Booms;
use hollow_steps::enemy::Enemy;
use hollow_steps::enemy_attack::{AttackFeedback, Projectile};
use hollow_steps::game::GameState;
use hollow_steps::juice::Ghosts;
use hollow_steps::player_body::PlayerBody;
use hollow_steps::scene_look::SceneLook;
use hollow_steps::sprite::anim::{self, Creature, Hero, HeroAnimator};
use macroquad::prelude::*;

use crate::sprite_draw::{whole, Sheet, Sprites, Stand};
use crate::{body_draw, scene_danger};

/// Seconds between the loops of neighboring enemies, so they do not move in step.
const LOOP_SPREAD: f32 = 0.37;
/// With Reduce flashing: how much of a hurt flash is left, and the steady warning strength.
const CALM_HURT: f32 = 0.35;
pub const CALM_PULSE: f32 = 0.5;

/// Everything needed to draw the characters, kept between frames.
pub struct Cast {
    sprites: Sprites,
    pub look: SceneLook,
    hero: HeroAnimator,
    booms: Booms,
    ghosts: Ghosts,
    /// The Reduce flashing setting, set before each draw.
    pub calm: bool,
    /// Seconds of play, which time the idle and walking loops.
    clock: f32,
}

impl Cast {
    /// Loads the sheets and the scene look. Problems come back to be shown; what could not be
    /// read draws the old way.
    pub fn load() -> (Self, Option<String>) {
        let root = assets::assets_root();
        let (sprites, sprite_error) = Sprites::load(&root);
        let (look, look_error) = match SceneLook::load(&root) {
            Ok(look) => (look, None),
            Err(error) => (SceneLook::default(), Some(error)),
        };
        let cast = Self {
            sprites,
            look,
            hero: HeroAnimator::default(),
            booms: Booms::default(),
            ghosts: Ghosts::default(),
            calm: false,
            clock: 0.0,
        };
        (cast, sprite_error.or(look_error))
    }

    /// F5: reads both again, keeping the old ones if something is wrong.
    pub fn reload(&mut self) -> Result<(), String> {
        let root = assets::assets_root();
        let look = SceneLook::load(&root)?;
        let (sprites, error) = Sprites::load(&root);
        if let Some(error) = error {
            return Err(error);
        }
        self.sprites = sprites;
        self.look = look;
        Ok(())
    }

    /// The sheets, for what else is drawn from them (pickups, props).
    pub fn sprites(&self) -> &Sprites {
        &self.sprites
    }

    /// One game step: follows what the player is doing.
    pub fn tick(&mut self, game: &GameState, run_speed: f32, step: f32) {
        self.clock += step;
        let player = game.player();
        let velocity = player.velocity();
        let hero = Hero {
            health: player.health().current(),
            swing: player
                .swing_progress()
                .map(|progress| (player.attack().strike(), progress)),
            dash: player.dash_progress(),
            healing: game.vitals().heal_active(),
            wall_slide: player.is_wall_sliding(),
            grounded: player.is_grounded(),
            rising: velocity.y < 0.0,
            running: velocity.x.abs() > run_speed,
        };
        self.hero.tick(&hero, step);
        let feet = player.position() + vec2(0.0, player.size().y / 2.0);
        let dashing = player
            .dash_progress()
            .map(|_| (feet, player.facing() < 0.0));
        self.ghosts.tick(dashing, step);
        let room = game.room();
        let blasts = room.enemies.iter().flat_map(|enemy| {
            let behavior = enemy.behavior();
            behavior.blasts().iter().chain(behavior.rings())
        });
        let rings = room.boss_special.iter().flat_map(|boss| boss.rings());
        let exploded = blasts
            .filter(|blast| blast.exploded)
            .map(|blast| (blast.position, blast.radius))
            .chain(
                rings
                    .filter(|ring| ring.exploded())
                    .map(|ring| (ring.position(), ring.radius())),
            );
        self.booms.tick(exploded, step);
    }

    /// Forgets what was in flight in the room just left.
    pub fn leave_room(&mut self) {
        self.booms.clear();
        self.ghosts.clear();
    }

    /// The blasts that have just hit.
    pub fn booms(&self) {
        for boom in self.booms.live() {
            scene_danger::boom(boom.center, boom.radius, boom.age, !self.calm);
        }
    }

    fn sheet_of<'a>(
        &'a self,
        body: Option<&'a BodyInstance>,
    ) -> Option<(&'a Sheet, &'a BodyInstance)> {
        let body = body?;
        let sheet = self.sprites.get(body.visual.sprite.as_deref()?)?;
        Some((sheet, body))
    }

    /// Draws an enemy and returns the top of its picture, for the health bar.
    pub fn enemy(&self, enemy: &Enemy, index: usize) -> f32 {
        let Some((sheet, body)) = self.sheet_of(enemy.body()) else {
            body_draw::draw_enemy_body(enemy);
            return enemy.visual_center().y - enemy.visual_size().y / 2.0;
        };
        let warning = enemy
            .behavior()
            .warning(enemy.size())
            .map(|warning| (warning.feedback, warning.strength));
        let at = Stand {
            feet: enemy.position() + vec2(0.0, enemy.size().y / 2.0),
            facing_left: enemy.facing_left(),
            scale: whole(body.visual.scale),
        };
        let state = Creature {
            death: enemy.is_dead().then(|| 1.0 - enemy.opacity()),
            hurt: body.is_hurt(),
            pose: body.held_pose(),
            echo: body.echo(),
            warning: warning.is_some(),
            moving: enemy.is_moving(),
            clock: self.clock + index as f32 * LOOP_SPREAD,
        };
        self.creature(sheet, body, &state, warning, at);
        sheet.top(at)
    }

    /// Draws the boss from its sheet; false when it has none, so the caller draws shapes.
    pub fn boss(&self, boss: &BossSpecials) -> bool {
        let Some((sheet, body)) = self.sheet_of(boss.body()) else {
            return false;
        };
        let warning = boss.body_warning();
        let at = Stand {
            feet: boss.position() + vec2(0.0, boss.size().y / 2.0),
            facing_left: boss.facing_left(),
            scale: whole(body.visual.scale),
        };
        let state = Creature {
            death: boss.is_defeated().then(|| 1.0 - boss.opacity()),
            hurt: body.is_hurt(),
            pose: body.held_pose(),
            echo: body.echo(),
            warning: warning.is_some(),
            moving: boss.is_moving(),
            clock: self.clock,
        };
        self.creature(sheet, body, &state, warning, at);
        true
    }

    fn creature(
        &self,
        sheet: &Sheet,
        body: &BodyInstance,
        state: &Creature,
        warning: Option<(AttackFeedback, f32)>,
        at: Stand,
    ) {
        let Some((clip, frame)) = anim::creature(&sheet.meta, state) else {
            return;
        };
        let alpha = state
            .death
            .map_or(1.0, |progress| self.look.death_alpha(progress));
        sheet.draw(clip, frame, at, Color::new(1.0, 1.0, 1.0, alpha));
        if state.death.is_some() {
            return;
        }
        let wash = |tint: (f32, f32, f32), strength: f32| {
            if strength > 0.0 {
                sheet.wash(
                    clip,
                    frame,
                    at,
                    Color::new(tint.0, tint.1, tint.2, strength),
                );
            }
        };
        let flash = body.flash_strength();
        if flash > 0.0 {
            let flash = if self.calm { flash * CALM_HURT } else { flash };
            wash(body.visual.hurt.tint, flash);
        } else if let Some((feedback, strength)) = warning {
            let strength = if self.calm { CALM_PULSE } else { strength };
            let strength = strength * feedback.warning_tint_strength * self.look.warning_overlay;
            wash(feedback.tint, strength);
        }
    }

    /// Draws the player over its unchanged hitbox, white while the hurt flicker is on.
    pub fn player(&self, game: &GameState, player_body: Option<&PlayerBody>) {
        let player = game.player();
        let (position, size) = (player.position(), player.size());
        let flash = player.health().flash_on();
        let Some(body) = player_body else {
            let color = if flash {
                WHITE
            } else {
                Color::from_rgba(110, 160, 230, 255)
            };
            let top_left = position - size / 2.0;
            draw_rectangle(top_left.x, top_left.y, size.x, size.y, color);
            return;
        };
        let Some((sheet, instance)) = self.sheet_of(Some(body.body())) else {
            body_draw::draw_player(body, player);
            return;
        };
        let at = Stand {
            feet: position + vec2(0.0, size.y / 2.0),
            facing_left: player.facing() < 0.0,
            scale: whole(instance.visual.scale),
        };
        if let Some(clip) = sheet.meta.animations.get("dash") {
            for ghost in self.ghosts.live() {
                let stand = Stand {
                    feet: ghost.feet,
                    facing_left: ghost.facing_left,
                    scale: at.scale,
                };
                let color = Color::new(0.27, 0.88, 0.85, ghost.alpha());
                sheet.wash(clip, 0, stand, color);
            }
        }
        if let Some((clip, frame)) = self.hero.frame(&sheet.meta) {
            sheet.draw(clip, frame, at, WHITE);
            // Calm: one steady tint while invulnerable instead of a white flicker.
            if self.calm && player.health().is_invincible() {
                sheet.wash(clip, frame, at, Color::new(1.0, 1.0, 1.0, CALM_HURT));
            } else if !self.calm && flash {
                sheet.wash(clip, frame, at, WHITE);
            }
        }
    }

    /// The sword's crescent over exactly the area that hits; a plain box without its sheet.
    pub fn slash(&self, game: &GameState) {
        let player = game.player();
        let (Some(hitbox), Some(progress)) = (player.strike_hitbox(), player.swing_progress())
        else {
            return;
        };
        let attack = player.attack();
        // The part of the shared canvas each direction fills, in art pixels.
        let (name, used) = match attack.strike() {
            StrikeDirection::Forward => ("forward", vec2(19.0, 16.0)),
            StrikeDirection::Up => ("up", vec2(20.0, 19.0)),
            StrikeDirection::Down => ("down", vec2(20.0, 19.0)),
        };
        let clip = self.sprites.get("slash").and_then(|sheet| {
            let clip = sheet.meta.animations.get(name)?;
            Some((sheet, clip))
        });
        match clip {
            Some((sheet, clip)) => {
                let frame = clip.frame_at_progress(progress);
                sheet.stretched(clip, frame, used, hitbox, attack.direction() < 0.0);
            }
            None => draw_rectangle_lines(hitbox.x, hitbox.y, hitbox.w, hitbox.h, 2.0, GOLD),
        }
    }

    /// Shots in flight, in their attack's `tint` with a hot core.
    pub fn projectiles(&self, projectiles: &[Projectile], tint: (f32, f32, f32)) {
        let color = Color::new(tint.0, tint.1, tint.2, 1.0);
        let sheet = self.sprites.get("projectile").and_then(|sheet| {
            let shell = sheet.meta.animations.get("fly")?;
            let core = sheet.meta.animations.get("core")?;
            Some((sheet, shell, core))
        });
        for shot in projectiles {
            let Some((sheet, shell, core)) = sheet else {
                let top_left = shot.position - shot.size / 2.0;
                draw_rectangle(top_left.x, top_left.y, shot.size.x, shot.size.y, color);
                continue;
            };
            // The sheet's 6 px core matches a 12 px shot.
            let scale = whole(shot.size.x / 12.0);
            sheet.centered(
                shell,
                shell.frame_at(self.clock),
                shot.position,
                scale,
                color,
            );
            sheet.centered(core, core.frame_at(self.clock), shot.position, scale, WHITE);
        }
    }
}
