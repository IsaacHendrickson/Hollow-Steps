//! Everything the front end keeps between frames to show the game, with the tick and the draw
//! that use it. The frame loop (`main.rs`) and `--shot` (`shot_run`) both go through here, so a
//! screenshot is the picture play would show.

use hollow_steps::assets;
use hollow_steps::camera::{Camera, CameraConfig};
use hollow_steps::events::GameEvent;
use hollow_steps::game::GameState;
use hollow_steps::juice::{HurtEdge, Moment, NameCard, RoomFade};
use hollow_steps::player::PlayerInput;
use hollow_steps::player_body::PlayerBody;
use hollow_steps::prompts::{Prompts, Situation, ENEMY_NEAR};
use hollow_steps::room::RoomId;
use hollow_steps::room_name::room_title;
use hollow_steps::run::RunOutcome;
use hollow_steps::terrain_style::TerrainLook;
use hollow_steps::terrain_tiles::TileLook;
use macroquad::prelude::*;

use crate::backdrop_draw::Pictures;
use crate::scene_actors::Cast;
use crate::sprite_draw::snap;
use crate::startup::screen_camera;
use crate::tile_draw::TileSheets;
use crate::{
    effects, hud, hud_map, hud_pause, hud_run, hud_shop, postfx_pass, scene, screen_juice,
    title_scene, title_screen,
};

pub struct Presentation {
    /// The player's body; `None` draws the plain box.
    pub player_body: Option<PlayerBody>,
    /// The sprite sheets and what draws the characters with them.
    cast: Cast,
    effects: effects::Effects,
    hud: hud::Hud,
    post_pass: postfx_pass::PostPass,
    /// The world is drawn at the virtual resolution into this target.
    screen: RenderTarget,
    view: Vec2,
    /// The terrain's tiles, rebuilt only when the room, its solids or its palette change.
    ground: scene::Ground,
    camera: Camera,
    camera_room: RoomId,
    hurt: HurtEdge,
    fade: RoomFade,
    card: NameCard,
    /// The room's name in the corner, which fades after a moment in the room.
    title: NameCard,
    prompts: Prompts,
    /// Set from the tick a run ends in death or victory until its result is left.
    moment: Option<Moment>,
}

impl Presentation {
    /// Loads the drawing settings and the player's body. A file that cannot be used does not stop
    /// the game: its reason comes back to be shown.
    pub fn load(game: &GameState, screen: RenderTarget, view: Vec2) -> (Self, Option<String>) {
        let root = assets::assets_root();
        let (effects, effects_error) = effects::Effects::load(&root);
        // The health and mana bars' settings.
        let (hud, hud_error) = hud::Hud::load(&root, effects.particle_config());
        // Vignette and glow over the world picture.
        let (post_pass, post_error) = postfx_pass::PostPass::load(&root, view);
        let (player_body, body_error) = match PlayerBody::load(&root) {
            Ok(body) => (body, None),
            Err(error) => (None, Some(error)),
        };
        let (cast, cast_error) = Cast::load();
        let (sheets, tile_error) = TileSheets::load();
        let (pictures, picture_error) = Pictures::load();
        let mut presentation = Self {
            player_body,
            cast,
            effects,
            hud,
            post_pass,
            screen,
            view,
            ground: scene::Ground {
                sheets,
                tiles: TileLook::default(),
                shapes: TerrainLook::default(),
                pictures,
                pickups: Default::default(),
            },
            camera: new_camera(game, view),
            camera_room: game.room().id,
            hurt: HurtEdge::default(),
            fade: RoomFade::default(),
            card: NameCard::default(),
            title: NameCard::default(),
            prompts: Prompts::default(),
            moment: None,
        };
        presentation.name_room(game);
        let error = cast_error
            .or(tile_error)
            .or(picture_error)
            .or(body_error)
            .or(post_error)
            .or(hud_error)
            .or(effects_error);
        (presentation, error)
    }

    /// F5: reads the drawing settings and the player's body again.
    pub fn reload(&mut self) -> Result<(), String> {
        let root = assets::assets_root();
        self.effects.reload()?;
        self.hud.reload(&root, self.effects.particle_config())?;
        self.post_pass.reload(&root)?;
        self.cast.reload()?;
        let (sheets, tile_error) = TileSheets::load();
        if let Some(error) = tile_error {
            return Err(error);
        }
        self.ground.sheets = sheets;
        let (pictures, picture_error) = Pictures::load();
        if let Some(error) = picture_error {
            return Err(error);
        }
        self.ground.pictures = pictures;
        self.player_body = PlayerBody::load(&root)?;
        Ok(())
    }

    /// The world changed under the picture: drops its effects and points the camera afresh.
    pub fn restart(&mut self, game: &GameState) {
        self.effects.clear();
        self.hud.clear();
        self.hurt.clear();
        self.moment = None;
        self.enter_room(game);
    }

    /// A different room is on screen: fade into it and name its boss.
    fn enter_room(&mut self, game: &GameState) {
        self.cast.leave_room();
        self.fade.start();
        self.card.clear();
        self.name_room(game);
        if let Some(boss) = game.room().boss_special.as_ref() {
            if !boss.is_defeated() {
                self.card.show(boss.name().to_owned());
            }
        }
        self.snap_camera(game);
    }

    fn name_room(&mut self, game: &GameState) {
        let room = game.room();
        self.title.show(room_title(room.id, room.name.as_deref()));
    }

    /// Puts the camera straight on the player, without following there.
    pub fn snap_camera(&mut self, game: &GameState) {
        self.camera = new_camera(game, self.view);
        self.camera_room = game.room().id;
    }

    /// One fixed tick of the game and of everything that moves with it.
    pub fn tick(&mut self, game: &mut GameState, input: PlayerInput, step: f32) {
        game.update(input, step);
        self.prompts.update(situation(game, input));
        if !game.is_paused() {
            let run_speed = self
                .player_body
                .as_ref()
                .map_or(0.0, |body| body.look().run_speed);
            self.cast.tick(game, run_speed, step);
            self.effects.update(step);
            self.hurt.tick(step);
            self.fade.tick(step);
            self.card.tick(step);
            self.title.tick(step);
            self.hud.update(step);
            if let Some(body) = &mut self.player_body {
                let player = game.player();
                body.update(
                    player.is_grounded(),
                    player.velocity(),
                    player.strike_hitbox().is_some(),
                    step,
                );
            }
        }
        if game.room().id == self.camera_room {
            let player = game.player();
            self.camera.update(
                player.position(),
                player.facing(),
                game.camera_bounds(),
                self.view,
                step,
            );
        } else {
            self.enter_room(game);
        }
        self.tick_moment(game, step);
    }

    /// Starts and ages the death or victory moment. The world is frozen by then.
    fn tick_moment(&mut self, game: &GameState, step: f32) {
        let Some(result) = game.run_result() else {
            self.moment = None;
            return;
        };
        // The hit that ended the run fades out instead of freezing with the world.
        self.hurt.tick(step);
        if let Some(moment) = &mut self.moment {
            moment.tick(step);
            return;
        }
        let boss = game.room().boss_special.as_ref();
        self.moment = match result.outcome {
            RunOutcome::Died => Some(Moment::new(false, game.player().position())),
            RunOutcome::Cleared => {
                let at = boss.map_or(game.player().position(), |boss| boss.visual_center());
                Some(Moment::new(true, at))
            }
            RunOutcome::Abandoned => None,
        };
    }

    /// Hands what happened since the last call to the particles, sounds and bars.
    pub fn deliver_events(&mut self, game: &mut GameState, volume: f32) {
        let events = game.take_located_events();
        self.effects.handle(&events, volume);
        if events.iter().any(|e| e.event == GameEvent::PlayerDamaged) {
            self.hurt.hit();
        }
        // A boss that is not the last one falls without ending the run.
        if events.iter().any(|e| e.event == GameEvent::BossDefeated) {
            if let Some(boss) = &game.room().boss_special {
                self.card.show(format!("{} falls", boss.name()));
            }
        }
        self.hud.handle(
            &events,
            self.view,
            game.vitals().max_health(),
            game.base_max_health(),
        );
    }

    /// Draws the frame: world, post-process, then the HUD and whichever screen is open. `clock`
    /// (seconds) times the hazards' movement. Returns the finished picture, still set as the
    /// drawing target, and the world rectangle it shows.
    pub fn draw(&mut self, game: &GameState, clock: f32) -> (RenderTarget, Rect) {
        let view = self.view;
        let calm = game.settings().reduce_flashing;
        self.cast.calm = calm;
        // Screen shake moves only the picture, not the camera that follows the player.
        let mut world_view = self.camera.view_rect_shaken(view, game.shake_offset());
        // The camera rests on whole art pixels, so sprites never shimmer against the world.
        world_view.x = snap(world_view.x);
        world_view.y = snap(world_view.y);
        set_camera(&screen_camera(world_view, Some(self.screen.clone())));
        scene::draw_scene(
            game,
            &self.cast,
            self.player_body.as_ref(),
            &mut self.ground,
            self.camera.view_rect(view),
            clock,
        );
        self.effects.draw();
        // The HUD is drawn after the post-process pass so the vignette never dims it.
        let frame = self.post_pass.process(&self.screen, view);
        set_camera(&screen_camera(
            Rect::new(0.0, 0.0, view.x, view.y),
            Some(frame.clone()),
        ));
        if game.title_open() {
            title_scene::draw(game, &self.cast, &mut self.ground, view, clock);
            title_screen::draw(game, view);
        } else {
            // A room entered since the last tick is covered until the camera is on it.
            let covered = game.room().id != self.camera_room;
            let fade = if covered { 1.0 } else { self.fade.alpha() };
            screen_juice::cover(view, fade);
            let hurt = self.hurt.alpha() * if calm { 0.5 } else { 1.0 };
            screen_juice::edge(view, (1.0, 0.31, 0.427), hurt);
            let title_alpha = self.title.shown().map_or(0.0, |(_, alpha)| alpha);
            hud::draw_hud(game, &self.hud, view, title_alpha);
            if !game.is_paused() && game.run_result().is_none() {
                if let Some(line) = self.prompts.line(game.keybinds()) {
                    hud::draw_prompt(&line, game, view);
                }
            }
            // The health bar's damage particles, in screen space on top of the HUD.
            self.hud.draw_particles();
            if game.testing_room() {
                hud::draw_test_banner(view);
            }
            if game.inventory_open() {
                hud::draw_inventory(game, view);
            }
            if game.map_open() {
                hud_map::draw_map(game, view);
            }
            if game.shop_open() {
                hud_shop::draw_shop(game, view);
            }
            if let Some((text, alpha)) = self.card.shown() {
                if game.run_result().is_none() && !game.is_paused() {
                    screen_juice::card(view, text, alpha);
                }
            }
        }
        let pause_seed = game.pause_seed_label();
        hud_pause::draw_pause_menu(
            game.pause_menu(),
            game.keybinds(),
            game.settings(),
            pause_seed.as_deref(),
            view,
        );
        if !game.title_open() {
            match &self.moment {
                Some(moment) if !moment.panel_ready() => {
                    let at = moment.at - world_view.point();
                    screen_juice::moment(view, moment, at, !calm);
                }
                _ => hud_run::draw_result(game, view),
            }
        }
        (frame, world_view)
    }
}

/// What the HUD's hints are decided from.
fn situation(game: &GameState, input: PlayerInput) -> Situation {
    let at = game.player().position();
    let near = |other: Vec2| other.distance(at) <= ENEMY_NEAR;
    let room = game.room();
    let enemy_near = room
        .enemies
        .iter()
        .any(|enemy| !enemy.is_dead() && near(enemy.position()))
        || room
            .boss_special
            .as_ref()
            .is_some_and(|boss| !boss.is_defeated() && near(boss.visual_center()));
    let vitals = game.vitals();
    Situation {
        input,
        enemy_near,
        should_heal: vitals.health() <= vitals.max_health() / 2.0 && vitals.mana() > 0.0,
    }
}

fn new_camera(game: &GameState, view: Vec2) -> Camera {
    let player = game.player();
    Camera::new(
        CameraConfig::default(),
        player.position(),
        player.facing(),
        game.camera_bounds(),
        view,
    )
}
