//! Everything the front end keeps between frames to show the game, with the tick and the draw
//! that use it. The frame loop (`main.rs`) and `--shot` (`shot_run`) both go through here, so a
//! screenshot is the picture play would show.

use hollow_steps::assets;
use hollow_steps::camera::{Camera, CameraConfig};
use hollow_steps::events::GameEvent;
use hollow_steps::game::GameState;
use hollow_steps::juice::HurtEdge;
use hollow_steps::player::PlayerInput;
use hollow_steps::player_body::PlayerBody;
use hollow_steps::room::RoomId;
use hollow_steps::terrain_style::TerrainLook;
use hollow_steps::terrain_tiles::TileLook;
use macroquad::prelude::*;

use crate::backdrop_draw::Pictures;
use crate::scene_actors::Cast;
use crate::sprite_draw::snap;
use crate::startup::screen_camera;
use crate::tile_draw::TileSheets;
use crate::{
    effects, hud, hud_map, hud_run, hud_shop, postfx_pass, scene, screen_juice, title_screen,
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
        let presentation = Self {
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
        };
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
        self.cast.leave_room();
        self.snap_camera(game);
    }

    /// Puts the camera straight on the player, without following there.
    pub fn snap_camera(&mut self, game: &GameState) {
        self.camera = new_camera(game, self.view);
        self.camera_room = game.room().id;
    }

    /// One fixed tick of the game and of everything that moves with it.
    pub fn tick(&mut self, game: &mut GameState, input: PlayerInput, step: f32) {
        game.update(input, step);
        if !game.is_paused() {
            let run_speed = self
                .player_body
                .as_ref()
                .map_or(0.0, |body| body.look().run_speed);
            self.cast.tick(game, run_speed, step);
            self.effects.update(step);
            self.hurt.tick(step);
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
            self.cast.leave_room();
            self.snap_camera(game);
        }
    }

    /// Hands what happened since the last call to the particles, sounds and bars.
    pub fn deliver_events(&mut self, game: &mut GameState, volume: f32) {
        let events = game.take_located_events();
        self.effects.handle(&events, volume);
        if events.iter().any(|e| e.event == GameEvent::PlayerDamaged) {
            self.hurt.hit();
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
            title_screen::draw(game, view);
        } else {
            screen_juice::edge(view, (1.0, 0.31, 0.427), self.hurt.alpha());
            hud::draw_hud(game, &self.hud, view);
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
        }
        let pause_seed = game.pause_seed_label();
        hud::draw_pause_menu(
            game.pause_menu(),
            game.keybinds(),
            game.settings(),
            pause_seed.as_deref(),
            view,
        );
        if !game.title_open() {
            hud_run::draw_result(game, view);
        }
        (frame, world_view)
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
