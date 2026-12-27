//! Macroquad drawing of the interface's pixel font. `text` and `measure` take a size as
//! macroquad's `draw_text` does; `pixel_font` picks the whole-pixel scale for it.

use std::cell::OnceCell;

use hollow_steps::pixel_font::{scale_for, PixelFont, CAP_ROWS, CELL_ROWS};
use hollow_steps::sprite::{Atlas, SheetMeta, SheetSource, ART_PIXEL};
use macroquad::prelude::*;

use crate::sprite_draw::snap;

/// The dark copy under every letter, which keeps it readable over a bright backdrop.
const SHADOW: (f32, f32, f32, f32) = (0.027, 0.024, 0.06, 0.85);

thread_local! {
    static FONT: OnceCell<(PixelFont, Texture2D)> = const { OnceCell::new() };
}

/// A texture of `atlas` with sharp pixels.
pub fn texture(atlas: &Atlas) -> Texture2D {
    let texture = Texture2D::from_rgba8(atlas.width as u16, atlas.height as u16, &atlas.rgba);
    texture.set_filter(FilterMode::Nearest);
    texture
}

fn with_font<T>(run: impl FnOnce(&PixelFont, &Texture2D) -> T) -> T {
    FONT.with(|cell| {
        let (font, art) = cell.get_or_init(|| {
            let font = PixelFont::built_in();
            let art = texture(&font.atlas);
            (font, art)
        });
        run(font, art)
    })
}

/// What `text` covers: its width, and the height of a capital, which is also how far the top
/// is above the baseline.
pub struct Measured {
    pub width: f32,
    pub height: f32,
    pub offset_y: f32,
}

pub fn measure(text: &str, size: f32) -> Measured {
    let height = CAP_ROWS as f32 * scale_for(size);
    Measured {
        width: with_font(|font, _| font.width(text, size)),
        height,
        offset_y: height,
    }
}

/// `text` with its left end at `x` and its letters standing on `baseline`.
pub fn text(text: impl AsRef<str>, x: f32, baseline: f32, size: f32, color: Color) {
    let scale = scale_for(size);
    let top = snap(baseline - CAP_ROWS as f32 * scale);
    let left = snap(x);
    let (r, g, b, a) = SHADOW;
    let shadow = Color::new(r, g, b, a * color.a);
    with_font(|font, art| {
        for (offset, tint) in [(2.0, shadow), (0.0, color)] {
            for (column, glyph) in font.place(text.as_ref()) {
                let cell = vec2(glyph.columns as f32, CELL_ROWS as f32);
                draw_texture_ex(
                    art,
                    left + column as f32 * scale + offset,
                    top + offset,
                    tint,
                    DrawTextureParams {
                        dest_size: Some(cell * scale),
                        source: Some(Rect::new(glyph.x as f32, glyph.y as f32, cell.x, cell.y)),
                        ..Default::default()
                    },
                );
            }
        }
    });
}

/// A sheet of `assets/sprite_src/` that is built into the program, as first frames by name.
struct Built {
    meta: SheetMeta,
    art: Texture2D,
}

impl Built {
    fn new(source: &str) -> Self {
        let (meta, atlas) = SheetSource::parse(source)
            .expect("a built-in interface sheet")
            .build();
        let art = texture(&atlas);
        Self { meta, art }
    }

    /// The first frame of `name`, its top left at `at`, each art pixel two screen pixels.
    fn draw(&self, name: &str, at: Vec2) {
        let Some(clip) = self.meta.animations.get(name) else {
            return;
        };
        let (x, y, width, height) = self.meta.frame_rect(clip, 0);
        let size = vec2(width as f32, height as f32);
        draw_texture_ex(
            &self.art,
            snap(at.x),
            snap(at.y),
            WHITE,
            DrawTextureParams {
                dest_size: Some(size * ART_PIXEL),
                source: Some(Rect::new(x as f32, y as f32, size.x, size.y)),
                ..Default::default()
            },
        );
    }
}

thread_local! {
    static ICONS: OnceCell<[Built; 2]> = const { OnceCell::new() };
}

/// A HUD icon ("heart", "wisp" or "coin"), 20 pixels square, centered on `center`.
pub fn icon(name: &str, center: Vec2) {
    ICONS.with(|cell| {
        let [icons, coin] = cell.get_or_init(|| {
            [
                Built::new(include_str!("../assets/sprite_src/icons.ron")),
                Built::new(include_str!("../assets/sprite_src/coin.ron")),
            ]
        });
        let at = center - Vec2::splat(5.0 * ART_PIXEL);
        if name == "coin" {
            coin.draw("idle", at);
        } else {
            icons.draw(name, at);
        }
    });
}
