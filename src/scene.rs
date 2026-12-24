//! Macroquad drawing of the world: background layers, the room's boundary and terrain, exits,
//! items, charms, coins, enemies, the boss and the player. Call with the world camera set.

use hollow_steps::background::{self, Shape};
use hollow_steps::boss_special::BossSpecials;
use hollow_steps::coin::COIN_RADIUS;
use hollow_steps::game::GameState;
use hollow_steps::item::ITEM_SIZE;
use hollow_steps::player_body::PlayerBody;
use hollow_steps::room::Room;
use hollow_steps::room_charms::CHARM_SIZE;
use hollow_steps::scene_look::{Backdrop, SceneLook};
use hollow_steps::terrain_style::{RoomInputs, TerrainLook};
use hollow_steps::terrain_tiles::TileLook;
use macroquad::prelude::*;

use crate::backdrop_draw::Pictures;
use crate::scene_actors::Cast;
use crate::tile_draw::TileSheets;
use crate::{body_draw, scene_hazards, scene_locks, scene_puzzles, scene_shop, terrain_draw};

/// The terrain drawing kept between frames: the tile sets, this room's tiles, and the shapes
/// drawn instead when no tile set loads.
pub struct Ground {
    pub sheets: TileSheets,
    pub tiles: TileLook,
    pub shapes: TerrainLook,
    pub pictures: Pictures,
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
    let player = game.player();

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
    scene_hazards::draw_hazards(&room.hazards, camera_view, clock);
    scene_puzzles::draw_puzzles(&room.puzzles, camera_view);
    for exit in &room.exits {
        let zone = exit.zone(room.bounds);
        if exit.is_door() {
            draw_door(zone, room.exits_locked());
            scene_locks::draw_lock(exit, zone);
            continue;
        }
        draw_rectangle(
            zone.x,
            zone.y,
            zone.w,
            zone.h,
            if room.exits_locked() {
                Color::from_rgba(220, 65, 70, 190)
            } else {
                Color::from_rgba(82, 172, 164, 100)
            },
        );
        if room.exits_locked() {
            draw_rectangle_lines(zone.x, zone.y, zone.w, zone.h, 3.0, RED);
        }
        scene_locks::draw_lock(exit, zone);
    }
    // Shown by the same rule that lets Up open the door (`GameState::door_in_reach`).
    if let Some(door) = game.door_in_reach() {
        draw_door_prompt(door.zone(room.bounds), room.bounds);
    }
    scene_shop::draw_shop(game);
    for item in game.items() {
        let nearby = item.can_pick_up(player);
        let top_left = item.position - ITEM_SIZE / 2.0;
        draw_rectangle(
            top_left.x,
            top_left.y,
            ITEM_SIZE.x,
            ITEM_SIZE.y,
            if nearby { YELLOW } else { GOLD },
        );
        if nearby {
            draw_rectangle_lines(
                top_left.x - 3.0,
                top_left.y - 3.0,
                ITEM_SIZE.x + 6.0,
                ITEM_SIZE.y + 6.0,
                2.0,
                WHITE,
            );
            draw_text(
                format!("Up: pick up {}", item.item.name()),
                top_left.x - 80.0,
                top_left.y - 16.0,
                20.0,
                WHITE,
            );
        }
    }
    for charm in game.room_charms() {
        let top_left = charm.position - CHARM_SIZE / 2.0;
        let [r, g, b, a] = charm.color;
        draw_rectangle(
            top_left.x,
            top_left.y,
            CHARM_SIZE.x,
            CHARM_SIZE.y,
            Color::from_rgba(r, g, b, a),
        );
        draw_rectangle_lines(
            top_left.x,
            top_left.y,
            CHARM_SIZE.x,
            CHARM_SIZE.y,
            if charm.in_reach { 3.0 } else { 1.0 },
            WHITE,
        );
        if charm.in_reach {
            draw_text(
                format!("Up: pick up {}", charm.name),
                top_left.x - 80.0,
                top_left.y - 16.0,
                20.0,
                WHITE,
            );
        }
    }
    for coin in game.coins() {
        draw_circle(coin.position.x, coin.position.y, COIN_RADIUS, GOLD);
        draw_circle_lines(
            coin.position.x,
            coin.position.y,
            COIN_RADIUS - 2.0,
            1.0,
            YELLOW,
        );
    }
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
            let color = if blast.exploded { RED } else { ORANGE };
            draw_circle_lines(blast.position.x, blast.position.y, blast.radius, 2.0, color);
        }
        let top = cast.enemy(enemy, index);
        body_draw::draw_enemy_warning(enemy);
        cast.projectiles(
            enemy.behavior().projectiles(),
            enemy.behavior().projectile_feedback().tint,
        );
        // The health bar sits over the drawn picture, not the hitbox.
        let size = enemy.visual_size();
        let left = enemy.visual_center().x - size.x / 2.0;
        draw_rectangle(left, top - 8.0, size.x, 4.0, DARKGRAY);
        draw_rectangle(
            left,
            top - 8.0,
            size.x * f32::from(enemy.health()) / f32::from(enemy.max_health()),
            4.0,
            RED,
        );
    }
    if let Some(boss) = &room.boss_special {
        draw_boss_special(cast, boss, bounds.floor_y);
    }
    cast.player(game, player_body);
    cast.slash(game);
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
fn draw_sky(backdrop: &Backdrop, camera_view: Rect) {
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

fn draw_boss_special(cast: &Cast, boss: &BossSpecials, floor_y: f32) {
    if !boss.is_defeated() {
        body_draw::draw_boss_warning(boss);
        cast.projectiles(boss.projectiles(), boss.projectile_feedback().tint);
        if let Some((target_x, radius)) = boss.landing_preview() {
            draw_rectangle(target_x - radius, floor_y - 12.0, radius * 2.0, 12.0, RED);
        }
        for ring in boss.rings() {
            let color = if ring.exploded() { ORANGE } else { RED };
            draw_circle_lines(
                ring.position().x,
                ring.position().y,
                ring.radius(),
                3.0,
                color,
            );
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
            WHITE,
        );
        // A boss with a body fades out over the flash; without one there is nothing to draw.
        body_draw::draw_boss_body(boss);
    }
}

/// A door: a panel inside a frame, red while the room's exits are locked.
fn draw_door(zone: Rect, locked: bool) {
    let (frame, panel) = if locked {
        (RED, Color::from_rgba(220, 65, 70, 120))
    } else {
        (
            Color::from_rgba(214, 168, 92, 255),
            Color::from_rgba(120, 84, 40, 230),
        )
    };
    draw_rectangle(zone.x, zone.y, zone.w, zone.h, panel);
    draw_rectangle_lines(zone.x, zone.y, zone.w, zone.h, 3.0, frame);
}

/// The prompt over a door the player can enter: an upward arrow and "Up: enter", above the
/// door, or below it when the room has no space above.
fn draw_door_prompt(zone: Rect, room: Rect) {
    const LABEL: &str = "Up: enter";
    const SIZE: u16 = 20;
    let above = zone.y - 44.0 >= room.y;
    let x = zone.center().x;
    let (tip, base) = if above {
        (zone.y - 20.0, zone.y - 6.0)
    } else {
        (zone.bottom() + 6.0, zone.bottom() + 20.0)
    };
    draw_triangle(
        vec2(x, tip),
        vec2(x - 8.0, base),
        vec2(x + 8.0, base),
        WHITE,
    );
    let width = measure_text(LABEL, None, SIZE, 1.0).width;
    let baseline = if above {
        zone.y - 28.0
    } else {
        zone.bottom() + 40.0
    };
    draw_text(LABEL, x - width / 2.0, baseline, f32::from(SIZE), WHITE);
}
