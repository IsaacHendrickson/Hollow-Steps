//! Macroquad side of the backgrounds: the tileable theme layers in `assets/backdrops/` and the
//! landmark sprites in `assets/props/`.

use std::collections::HashMap;

use hollow_steps::assets;
use hollow_steps::background::{self, Prop};
use hollow_steps::scene_look::{Backdrop, ThemeLayer};
use hollow_steps::sprite::ART_PIXEL;
use macroquad::prelude::*;

/// The pictures, by folder-less name. A missing one is simply not drawn.
#[derive(Default)]
pub struct Pictures {
    textures: HashMap<String, Texture2D>,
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
        (Self { textures }, error)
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
