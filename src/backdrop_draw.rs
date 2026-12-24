//! Macroquad side of the backgrounds: the tileable theme layers in `assets/backdrops/` and the
//! landmark sprites in `assets/props/`.

use std::collections::HashMap;

use hollow_steps::assets;
use hollow_steps::background::{self, Prop};
use hollow_steps::scene_look::{Backdrop, Light, ThemeLayer};
use hollow_steps::sprite::ART_PIXEL;
use macroquad::prelude::*;

/// The pictures, by folder-less name. A missing one is simply not drawn.
#[derive(Default)]
pub struct Pictures {
    textures: HashMap<String, Texture2D>,
    /// A white disc that fades out in a few steps, tinted to make each light.
    halo: Option<Texture2D>,
}

/// Pixels across the halo picture, and how many steps its fade has.
const HALO: u16 = 64;
const HALO_STEPS: f32 = 12.0;

fn halo() -> Texture2D {
    let mut image = Image::gen_image_color(HALO, HALO, BLANK);
    let middle = f32::from(HALO) / 2.0;
    for y in 0..u32::from(HALO) {
        for x in 0..u32::from(HALO) {
            let from = vec2(x as f32 + 0.5, y as f32 + 0.5).distance(vec2(middle, middle));
            let fade = (1.0 - from / middle).max(0.0);
            let alpha = (fade * fade * HALO_STEPS).ceil() / HALO_STEPS;
            image.set_pixel(x, y, Color::new(1.0, 1.0, 1.0, alpha));
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

fn load_folder(folder: &str, out: &mut HashMap<String, Texture2D>) -> Result<(), String> {
    let folder = assets::assets_root().join(folder);
    let entries = std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
        if path.extension().is_none_or(|x| x != "png") {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let fail = |e: String| format!("{}: {e}", path.display());
        let bytes = std::fs::read(&path).map_err(|e| fail(e.to_string()))?;
        let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png))
            .map_err(|e| fail(e.to_string()))?;
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        out.insert(name.to_owned(), texture);
    }
    Ok(())
}

impl Pictures {
    pub fn load() -> (Self, Option<String>) {
        let mut textures = HashMap::new();
        let error = load_folder("backdrops", &mut textures)
            .and_then(|()| load_folder("props", &mut textures))
            .err();
        let halo = Some(halo());
        (Self { textures, halo }, error)
    }

    /// Draws a room's theme layers across the view. `travel` and `furthest` are how far the
    /// camera has moved into the room and how far it can.
    pub fn draw_theme(
        &self,
        layers: &[ThemeLayer],
        backdrop: &Backdrop,
        view: Rect,
        travel: Vec2,
        furthest: Vec2,
        mirrored: bool,
    ) {
        for (index, layer) in layers.iter().enumerate() {
            let Some(texture) = self.textures.get(&layer.image) else {
                continue;
            };
            let [r, g, b] = if index == 0 {
                backdrop.far
            } else {
                backdrop.near
            };
            let size = texture.size() * ART_PIXEL;
            let art = |v: f32| (v / ART_PIXEL).round() * ART_PIXEL;
            let start_x = art(background::tile_start(
                travel.x,
                furthest.x,
                layer.depth,
                size.x,
                mirrored,
            ));
            // The bottom of the picture meets the bottom of the view when the camera is at the
            // room's foot, and slides down as it climbs.
            let drop = art((furthest.y - travel.y) * layer.depth);
            let lowest = view.h - size.y + drop;
            let rows = if layer.tile_up { 3 } else { 1 };
            for row in 0..rows {
                let y = view.y + lowest - row as f32 * size.y;
                let mut x = start_x;
                while x < view.w + size.x {
                    draw_texture_ex(
                        texture,
                        view.x + x,
                        y,
                        Color::from_rgba(r, g, b, 255),
                        DrawTextureParams {
                            dest_size: Some(size),
                            flip_x: mirrored,
                            ..Default::default()
                        },
                    );
                    x += size.x;
                }
            }
        }
    }

    /// Draws `light` around `at`; nothing when there is none.
    pub fn draw_light(&self, light: Option<&Light>, at: Vec2) {
        let (Some(light), Some(halo)) = (light, &self.halo) else {
            return;
        };
        let [r, g, b] = light.color;
        let mut color = Color::from_rgba(r, g, b, 255);
        color.a = light.strength;
        let size = Vec2::splat(light.radius * 2.0);
        let top_left = at - size / 2.0;
        draw_texture_ex(
            halo,
            top_left.x,
            top_left.y,
            color,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
    }

    /// Draws a landmark centered on `at`.
    pub fn draw_prop(&self, art: Prop, at: Vec2, flip: bool) {
        let Some(texture) = self.textures.get(art.file()) else {
            return;
        };
        let size = texture.size() * ART_PIXEL;
        let top_left = at - size / 2.0;
        draw_texture_ex(
            texture,
            top_left.x,
            top_left.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                flip_x: flip,
                ..Default::default()
            },
        );
    }
}
