//! The built sprite sheets as textures, and drawing their frames on the art-pixel grid.

use std::collections::HashMap;
use std::path::Path;

use hollow_steps::sprite::{Clip, SheetMeta, ART_PIXEL, FOLDER};
use macroquad::prelude::*;

pub struct Sheet {
    pub meta: SheetMeta,
    art: Texture2D,
    /// The same shapes in solid white, for flashes and washes of color.
    silhouette: Texture2D,
}

#[derive(Default)]
pub struct Sprites {
    sheets: HashMap<String, Sheet>,
}

/// Where a character's picture stands.
#[derive(Clone, Copy)]
pub struct Stand {
    /// The bottom center of the hitbox, in world pixels.
    pub feet: Vec2,
    pub facing_left: bool,
    /// Whole-number size of the art pixel, 1 for every shipped character.
    pub scale: f32,
}

/// `value` on the art-pixel grid.
pub fn snap(value: f32) -> f32 {
    (value / ART_PIXEL).round() * ART_PIXEL
}

/// The whole-number sprite scale nearest to an authored body scale.
pub fn whole(scale: f32) -> f32 {
    scale.round().max(1.0)
}

impl Sprites {
    /// Reads every sheet. A missing folder means no sheets (characters draw as shapes); a sheet
    /// that cannot be used is left out and named in the returned message.
    pub fn load(assets: &Path) -> (Self, Option<String>) {
        let mut sprites = Self::default();
        let mut errors = Vec::new();
        let Ok(entries) = std::fs::read_dir(assets.join(FOLDER)) else {
            return (sprites, None);
        };
        for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
            if path.extension().is_none_or(|x| x != "ron") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            match load_sheet(&path) {
                Ok(sheet) => {
                    sprites.sheets.insert(name.to_owned(), sheet);
                }
                Err(error) => errors.push(format!("{}: {error}", path.display())),
            }
        }
        errors.sort();
        let error = (!errors.is_empty()).then(|| errors.join("\n"));
        (sprites, error)
    }

    pub fn get(&self, name: &str) -> Option<&Sheet> {
        self.sheets.get(name)
    }
}

fn load_sheet(path: &Path) -> Result<Sheet, String> {
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let meta = SheetMeta::parse(&text)?;
    let bytes = std::fs::read(path.with_extension("png")).map_err(|error| error.to_string())?;
    let mut image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png))
        .map_err(|error| error.to_string())?;
    let (width, height) = meta.atlas_size();
    if (u32::from(image.width), u32::from(image.height)) != (width, height) {
        return Err(format!(
            "the PNG is not {width}x{height}: run `cargo run --example make_sprites`"
        ));
    }
    let art = texture(&image);
    for pixel in image.bytes.as_chunks_mut::<4>().0 {
        pixel[0..3].fill(255);
    }
    let silhouette = texture(&image);
    Ok(Sheet {
        meta,
        art,
        silhouette,
    })
}

fn texture(image: &Image) -> Texture2D {
    let texture = Texture2D::from_image(image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

impl Sheet {
    /// One frame of `clip`, its anchor on the feet.
    pub fn draw(&self, clip: &Clip, frame: usize, at: Stand, tint: Color) {
        self.blit(&self.art, clip, frame, at, tint);
    }

    /// The frame's shape filled with `color`, over what `draw` put there.
    pub fn wash(&self, clip: &Clip, frame: usize, at: Stand, color: Color) {
        self.blit(&self.silhouette, clip, frame, at, color);
    }

    fn blit(&self, texture: &Texture2D, clip: &Clip, frame: usize, at: Stand, color: Color) {
        let (x, y, width, height) = self.meta.frame_rect(clip, frame);
        let size = vec2(width as f32, height as f32);
        let pixel = ART_PIXEL * at.scale;
        let anchor = vec2(self.meta.anchor.0 as f32, self.meta.anchor.1 as f32);
        // Mirrored, the anchor is measured from the other side.
        let from_left = if at.facing_left {
            size.x - anchor.x
        } else {
            anchor.x
        };
        draw_texture_ex(
            texture,
            snap(at.feet.x) - from_left * pixel,
            snap(at.feet.y) - anchor.y * pixel,
            color,
            DrawTextureParams {
                dest_size: Some(size * pixel),
                source: Some(Rect::new(x as f32, y as f32, size.x, size.y)),
                flip_x: at.facing_left,
                ..Default::default()
            },
        );
    }

    /// The `source` art pixels of one frame, drawn over `dest` in world pixels. For pieces
    /// that tile a rectangle and are cut off at its edges, never stretched.
    pub fn part(&self, clip: &Clip, frame: usize, source: Rect, dest: Rect, tint: Color) {
        let (x, y, ..) = self.meta.frame_rect(clip, frame);
        draw_texture_ex(
            &self.art,
            dest.x,
            dest.y,
            tint,
            DrawTextureParams {
                dest_size: Some(dest.size()),
                source: Some(Rect::new(
                    x as f32 + source.x,
                    y as f32 + source.y,
                    source.w,
                    source.h,
                )),
                ..Default::default()
            },
        );
    }

    /// The world y of the highest solid pixel a character standing at `at` usually has.
    pub fn top(&self, at: Stand) -> f32 {
        let rows = self.meta.anchor.1 as f32 - self.meta.top as f32;
        snap(at.feet.y) - rows * ART_PIXEL * at.scale
    }

    /// A frame centered on `center` at `scale` art pixels per source pixel, tinted `color`.
    pub fn centered(&self, clip: &Clip, frame: usize, center: Vec2, scale: f32, color: Color) {
        let size = vec2(self.meta.size.0 as f32, self.meta.size.1 as f32);
        let at = Stand {
            feet: vec2(
                center.x,
                center.y + (self.meta.anchor.1 as f32 - size.y / 2.0) * ART_PIXEL * scale,
            ),
            facing_left: false,
            scale,
        };
        self.draw(clip, frame, at, color);
    }

    /// The top-left `used` art pixels of a frame, stretched over `dest` (the slash over the
    /// real hit area).
    pub fn stretched(&self, clip: &Clip, frame: usize, used: Vec2, dest: Rect, flip_x: bool) {
        let (x, y, ..) = self.meta.frame_rect(clip, frame);
        draw_texture_ex(
            &self.art,
            snap(dest.x),
            snap(dest.y),
            WHITE,
            DrawTextureParams {
                dest_size: Some(dest.size()),
                source: Some(Rect::new(x as f32, y as f32, used.x, used.y)),
                flip_x,
                ..Default::default()
            },
        );
    }
}
