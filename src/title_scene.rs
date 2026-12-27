//! The picture behind the title: the cave's layers sliding past, drifting motes, and the
//! wanderer walking the ground. Drawing only; `clock` (seconds) moves it.

use hollow_steps::game::GameState;
use hollow_steps::sprite::ART_PIXEL;
use hollow_steps::terrain_styles::RoomStyle;
use hollow_steps::terrain_tiles::TileQuad;
use macroquad::prelude::*;

use crate::scene::{draw_sky, Ground};
use crate::scene_actors::Cast;
use crate::sprite_draw::{snap, Stand};

const THEME: &str = "cave";
/// World pixels the ground slides each second, matched to the wanderer's stride.
const WALK_SPEED: f32 = 70.0;
/// The share of the run animation's own speed it plays at here.
const STRIDE: f32 = 0.7;
/// The parallax layers move as if the camera walked at this speed.
const DRIFT_SPEED: f32 = 36.0;
/// How far the ground's top is above the bottom of the view.
const GROUND_HEIGHT: f32 = 96.0;
const TILE: f32 = 16.0 * ART_PIXEL;
const MOTE: Color = Color::new(0.56, 0.94, 0.90, 1.0);

pub fn draw(game: &GameState, cast: &Cast, ground: &mut Ground, view: Vec2, clock: f32) {
    let screen = Rect::new(0.0, 0.0, view.x, view.y);
    let backdrop = cast.look.backdrop(THEME);
    draw_sky(backdrop, screen);
    let travel = vec2(clock.max(0.0) * DRIFT_SPEED, 0.0);
    ground.pictures.draw_theme(
        cast.look.theme_layers(THEME),
        backdrop,
        screen,
        travel,
        vec2(f32::MAX, 0.0),
        false,
    );
    draw_motes(view, clock);
    draw_ground(game, ground, view, clock);
    draw_wanderer(cast, view, clock);
}

/// Small lights rising slowly, each on its own path.
fn draw_motes(view: Vec2, clock: f32) {
    for index in 0..28 {
        let seed = index as f32 * 0.618_034;
        let rise = 6.0 + (seed * 5.0).fract() * 10.0;
        let sway = (clock * 0.6 + seed * 9.0).sin() * 8.0;
        let x = (seed.fract() * view.x + sway - clock * 8.0).rem_euclid(view.x);
        let y = ((seed * 3.0).fract() * view.y - clock * rise).rem_euclid(view.y);
        let glow = 0.25 + 0.35 * (clock + seed * 7.0).sin().abs();
        let color = Color::new(MOTE.r, MOTE.g, MOTE.b, glow);
        draw_rectangle(snap(x), snap(y), ART_PIXEL, ART_PIXEL, color);
    }
}

fn draw_ground(game: &GameState, ground: &mut Ground, view: Vec2, clock: f32) {
    let top = view.y - GROUND_HEIGHT;
    let walked = snap(clock.max(0.0) * WALK_SPEED);
    let first = (walked / TILE).floor() as i64;
    let across = (view.x / TILE) as i64 + 2;
    let mut quads = Vec::new();
    for column in first..first + across {
        let x = column as f32 * TILE - walked;
        let rows = (GROUND_HEIGHT / TILE).ceil() as i64;
        for row in 0..rows {
            let fill = match (column + row * 2).rem_euclid(4) {
                0 => "fill0",
                1 => "fill1",
                2 => "fill2",
                _ => "fill3",
            };
            let to = Rect::new(x, top + row as f32 * TILE, TILE, TILE);
            let from = (0.0, 0.0);
            quads.push(TileQuad {
                tile: fill,
                from,
                to,
            });
            // The surface is an overlay on the rock.
            if row == 0 {
                let tile = ["top0", "top1", "top2"][column.rem_euclid(3) as usize];
                quads.push(TileQuad { tile, from, to });
            }
        }
    }
    let styles = game.terrain_styles();
    let look = styles.resolve_or_default(&RoomStyle {
        preset: THEME.to_owned(),
        ..RoomStyle::default()
    });
    let screen = Rect::new(0.0, 0.0, view.x, view.y);
    ground
        .sheets
        .draw(&quads, THEME, &look, styles, screen, |point| point);
}

fn draw_wanderer(cast: &Cast, view: Vec2, clock: f32) {
    let Some(sheet) = cast.sprites().get("player") else {
        return;
    };
    let Some(clip) = sheet.meta.animations.get("run") else {
        return;
    };
    let at = Stand {
        feet: vec2(view.x * 0.22, view.y - GROUND_HEIGHT),
        facing_left: false,
        scale: 1.0,
    };
    sheet.draw(clip, clip.frame_at(clock * STRIDE), at, WHITE);
}
