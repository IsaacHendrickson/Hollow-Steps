//! Macroquad drawing of the world: background layers, the room's boundary and terrain, exits,
//! items, charms, coins, enemies, the boss and the player. Call with the world camera set.

use hollow_steps::background::{self, Shape};
use hollow_steps::boss_special::BossSpecials;
use hollow_steps::game::GameState;
use hollow_steps::player_body::PlayerBody;
use hollow_steps::room::Room;
use hollow_steps::scene_look::{Backdrop, SceneLook};
use hollow_steps::terrain_style::{RoomInputs, TerrainLook};
use hollow_steps::terrain_tiles::TileLook;
use macroquad::prelude::*;

use crate::backdrop_draw::Pictures;
use crate::scene_actors::Cast;
use crate::scene_pickups::Pickups;
use crate::tile_draw::TileSheets;
use crate::{
    body_draw, scene_danger, scene_enemy_bars, scene_exits, scene_hazards, scene_puzzles,
    scene_shop, terrain_draw,
};

/// The terrain drawing kept between frames: the tile sets, this room's tiles, and the shapes
/// drawn instead when no tile set loads.
pub struct Ground {
    pub sheets: TileSheets,
    pub tiles: TileLook,
    pub shapes: TerrainLook,
    pub pictures: Pictures,
    /// Remembers what lay in the room, to burst what has just been taken.
    pub pickups: Pickups,
}

/// Draws the world. `ground` keeps the room's terrain (boundary and solids) between frames. `camera_view` is the rectangle the camera shows before screen shake, which
/// the background layers use to work out their parallax. `clock` (seconds) times the hazards.
pub fn draw_scene(
    game: &GameState,
    cast: &Cast,
    player_body: Option<&PlayerBody>,
    ground: &mut Ground,
    camera_view: Rect,
    clock: f32,
) {
    let room = game.room();
    let bounds = game.world_bounds();

    let theme = if game.run_config().hub_room == Some(room.id) {
        "hub"
    } else {
        &room.terrain_style.preset
    };
    let backdrop = cast.look.backdrop(theme);
    draw_sky(backdrop, camera_view);
    let furthest = vec2(
        (room.bounds.w - camera_view.w).max(0.0),
        (room.bounds.h - camera_view.h).max(0.0),
    );
    let travel = vec2(
        (camera_view.x - room.bounds.x).clamp(0.0, furthest.x),
        (camera_view.y - room.bounds.y).clamp(0.0, furthest.y),
    );
    ground.pictures.draw_theme(
        cast.look.theme_layers(theme),
        backdrop,
        camera_view,
        travel,
        furthest,
        room.mirrored,
    );
    draw_background(room, &cast.look, backdrop, camera_view, &ground.pictures);
    // The boundary and the solids come from one draw list, rebuilt only when the room, its
    // solids or its look change.
    let inputs = RoomInputs {
        room: room.id,
        bounds: room.bounds,
        floor_y: bounds.floor_y,
        exits: &room.exits,
        solids: room.terrain.solids(),
    };
    let look = game
        .terrain_styles()
        .resolve_or_default(&room.terrain_style);
    let boundary = if ground.sheets.is_empty() {
        let terrain = ground.shapes.room_shapes(&inputs, &look);
        if !terrain.boundary {
            draw_flat_floor(room, bounds.floor_y);
        }
        terrain_draw::draw_shapes(terrain.shapes, camera_view);
        terrain.boundary
    } else {
        let hazards: Vec<Rect> = room.hazards.iter().map(|hazard| hazard.rect).collect();
        let (tiles, boundary) = ground.tiles.room_tiles(&inputs, &hazards, &look);
        if !boundary {
            // Without the boundary slabs the floor is the flat strip it always was.
            draw_flat_floor(room, bounds.floor_y);
        }
        // Screen shake moves the picture past the camera's rectangle, so cull loosely.
        let seen = Rect::new(
            camera_view.x - 64.0,
            camera_view.y - 64.0,
            camera_view.w + 128.0,
            camera_view.h + 128.0,
        );
        let preset = &room.terrain_style.preset;
        ground
            .sheets
            .draw(tiles, preset, &look, game.terrain_styles(), seen, |p| p);
        boundary
    };
    if !boundary {
        draw_rectangle_lines(
            room.bounds.x,
            room.bounds.y,
            room.bounds.w,
            room.bounds.h,
            2.0,
            Color::from_rgba(62, 70, 103, 255),
        );
    }
    draw_lights(game, &cast.look, &ground.pictures);
    scene_hazards::draw_hazards(&room.hazards, cast.sprites(), camera_view, clock);
    scene_puzzles::draw_puzzles(&room.puzzles, cast.sprites(), camera_view, clock);
    for exit in &room.exits {
        let zone = exit.zone(room.bounds);
        let shut = room.exits_locked();
        let glow = look.palette.highlight;
        scene_exits::draw_exit(exit, zone, shut, glow, cast.sprites(), camera_view);
    }
    // Shown by the same rule that lets Up open the door (`GameState::door_in_reach`).
    if let Some(door) = game.door_in_reach() {
        scene_exits::draw_door_prompt(door.zone(room.bounds), room.bounds);
    }
    scene_shop::draw_shop(game, cast.sprites(), clock);
    ground.pickups.draw(game, cast.sprites(), clock);
    for (index, enemy) in game.room().enemies.iter().enumerate() {
        if enemy.is_dead() {
            // A dying enemy only fades: its attacks, blasts and health bar are gone.
            cast.enemy(enemy, index);
            continue;
        }
        for blast in enemy
            .behavior()
            .blasts()
            .iter()
            .chain(enemy.behavior().rings())
        {
            if !blast.exploded {
                scene_danger::pending_circle(blast.position, blast.radius, clock);
            }
        }
        let top = cast.enemy(enemy, index);
        body_draw::draw_enemy_warning(enemy, clock, cast.calm);
        cast.projectiles(
            enemy.behavior().projectiles(),
            enemy.behavior().projectile_feedback().tint,
        );
        // The health bar sits over the drawn picture, not the hitbox.
        scene_enemy_bars::draw(enemy, top);
    }
    if let Some(boss) = &room.boss_special {
        draw_boss_special(cast, boss, bounds.floor_y, clock);
    }
    cast.booms();
    cast.player(game, player_body);
    cast.slash(game);
    ground.pickups.draw_bursts(cast.sprites(), clock);
}

/// The soft light around what glows in the room, drawn before those things.
fn draw_lights(game: &GameState, look: &SceneLook, pictures: &Pictures) {
    if let Some(at) = game.shop_position() {
        pictures.draw_light(look.light("shop"), at);
    }
    for switch in game.room().puzzles.switches() {
        pictures.draw_light(look.light("switch"), switch.rect.center());
    }
    for item in game.items() {
        pictures.draw_light(look.light("item"), item.position);
    }
    for charm in game.room_charms() {
        pictures.draw_light(look.light("charm"), charm.position);
    }
    for coin in game.coins() {
        pictures.draw_light(look.light("coin"), coin.position);
    }
}

/// The floor strip drawn when the room has no boundary: a flat fill under the floor line and
/// a light line along it.
fn draw_flat_floor(room: &Room, floor_y: f32) {
    draw_rectangle(
        room.bounds.x,
        floor_y,
        room.bounds.w,
        room.bounds.bottom() - floor_y,
        Color::from_rgba(34, 37, 58, 255),
    );
    draw_line(
        room.bounds.x,
        floor_y,
        room.bounds.right(),
        floor_y,
        4.0,
        Color::from_rgba(111, 122, 164, 255),
    );
}

/// The sky's gradient in flat bands two art pixels high, fixed to the screen. It reaches past the
/// view on every side so screen shake never shows an edge.
pub(crate) fn draw_sky(backdrop: &Backdrop, camera_view: Rect) {
    const BAND: f32 = 4.0;
    const MARGIN: f32 = 64.0;
    let [red, green, blue] = backdrop.sky(0.0);
    clear_background(Color::from_rgba(red, green, blue, 255));
    let mut y = -MARGIN;
    while y < camera_view.h + MARGIN {
        let [red, green, blue] = backdrop.sky((y + BAND / 2.0) / camera_view.h);
        draw_rectangle(
            camera_view.x - MARGIN,
            camera_view.y + y,
            camera_view.w + MARGIN * 2.0,
            BAND,
            Color::from_rgba(red, green, blue, 255),
        );
        y += BAND;
    }
}

/// Draws the room's own background layers back to front, each moved by its parallax offset and tinted
/// toward the preset's palette.
fn draw_background(
    room: &Room,
    scene_look: &SceneLook,
    backdrop: &Backdrop,
    camera_view: Rect,
    pictures: &Pictures,
) {
    for layer in &room.background {
        let offset = background::parallax_offset(
            camera_view.point(),
            room.bounds,
            camera_view.size(),
            layer.depth,
        );
        let (red, green, blue, alpha) = scene_look.layer_color(backdrop, layer.color, layer.depth);
        let color = Color::from_rgba(red, green, blue, alpha);
        for shape in &layer.shapes {
            match *shape {
                Shape::Rect { x, y, w, h } => {
                    draw_rectangle(x + offset.x, y + offset.y, w, h, color)
                }
                Shape::Circle { x, y, radius } => {
                    draw_circle(x + offset.x, y + offset.y, radius, color)
                }
                Shape::Triangle { a, b, c } => draw_triangle(
                    vec2(a.0, a.1) + offset,
                    vec2(b.0, b.1) + offset,
                    vec2(c.0, c.1) + offset,
                    color,
                ),
                Shape::Prop { art, x, y, flip } => {
                    let at = vec2(x, y) + offset;
                    let (glow_x, glow_y) = art.glow_at(flip);
                    let light = scene_look.light(art.file());
                    pictures.draw_light(light, at + vec2(glow_x, glow_y));
                    pictures.draw_prop(art, at, flip);
                }
            }
        }
    }
}

fn draw_boss_special(cast: &Cast, boss: &BossSpecials, floor_y: f32, clock: f32) {
    if !boss.is_defeated() {
        body_draw::draw_boss_warning(boss, clock, cast.calm);
        cast.projectiles(boss.projectiles(), boss.projectile_feedback().tint);
        if let Some((target_x, radius)) = boss.landing_preview() {
            scene_danger::landing(
                Rect::new(target_x - radius, floor_y - 12.0, radius * 2.0, 12.0),
                clock,
            );
        }
        for ring in boss.rings() {
            if !ring.exploded() {
                scene_danger::pending_circle(ring.position(), ring.radius(), clock);
            }
        }
        if cast.boss(boss) {
            // Drawn from its sprite sheet.
        } else if boss.body().is_some() {
            body_draw::draw_boss_body(boss);
        } else {
            // Drawn in the visual box; the hitbox (`boss.size()`) is only gameplay.
            let top_left = boss.visual_center() - boss.visual_size() / 2.0;
            draw_rectangle(
                top_left.x,
                top_left.y,
                boss.visual_size().x,
                boss.visual_size().y,
                if boss.is_telegraphing() {
                    ORANGE
                } else {
                    PURPLE
                },
            );
        }
    } else if boss.is_death_effect_active() && !cast.boss(boss) {
        draw_circle(
            boss.visual_center().x,
            boss.visual_center().y,
            boss.visual_size().x,
            Color::new(1.0, 1.0, 1.0, if cast.calm { 0.25 } else { 1.0 }),
        );
        // A boss with a body fades out over the flash; without one there is nothing to draw.
        body_draw::draw_boss_body(boss);
    }
}
