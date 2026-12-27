//! The interface's pixel font: the letter grids of `assets/sprite_src/font.ron` (written by
//! `tools/draw_ui.py`), built into the program, with their widths. Pure; `ui_draw` draws it.

use crate::sprite::{Atlas, SheetSource, ART_PIXEL};

/// Rows of a glyph above the baseline, and rows of the whole cell, in font pixels.
pub const CAP_ROWS: u32 = 7;
pub const CELL_ROWS: u32 = 9;
/// Columns a space takes, and the empty column after every letter.
const SPACE_COLUMNS: u32 = 3;
const TRACKING: u32 = 1;
const FIRST: u8 = b' ';
const LAST: u8 = b'~';
/// Drawn for a character the font does not have.
const MISSING: char = '?';

/// Screen pixels per font pixel for text asked for at `size`. Whole multiples of the art pixel
/// or one and a half of them, so every font pixel is the same size.
pub fn scale_for(size: f32) -> f32 {
    let steps = match size {
        s if s <= 25.0 => 1.0,
        s if s <= 34.0 => 1.5,
        s if s <= 44.0 => 2.0,
        s if s <= 52.0 => 2.5,
        _ => 3.0,
    };
    steps * ART_PIXEL
}

/// Where a letter is in the atlas and how many columns of it are used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    pub x: u32,
    pub y: u32,
    pub columns: u32,
}

pub struct PixelFont {
    pub atlas: Atlas,
    glyphs: Vec<Glyph>,
}

impl PixelFont {
    /// The font in the program. Panics only on a broken `font.ron`, which the tests rule out.
    pub fn built_in() -> Self {
        let source = SheetSource::parse(include_str!("../assets/sprite_src/font.ron"))
            .expect("the built-in font");
        let (meta, atlas) = source.build();
        let glyphs = (FIRST..=LAST)
            .map(|code| {
                let clip = &meta.animations[&format!("u{code:03}")];
                let (x, y, width, height) = meta.frame_rect(clip, 0);
                let solid = |column: &u32| {
                    (0..height).any(|row| {
                        atlas.rgba[(((y + row) * atlas.width + x + column) * 4 + 3) as usize] > 0
                    })
                };
                let columns = (0..width)
                    .filter(solid)
                    .max()
                    .map_or(SPACE_COLUMNS, |last| last + 1);
                Glyph { x, y, columns }
            })
            .collect();
        Self { atlas, glyphs }
    }

    pub fn glyph(&self, letter: char) -> Glyph {
        let letter = if (FIRST as char..=LAST as char).contains(&letter) {
            letter
        } else {
            MISSING
        };
        self.glyphs[letter as usize - FIRST as usize]
    }

    /// The letters of `text` with each one's left edge, in font pixels from the start.
    pub fn place<'a>(&'a self, text: &'a str) -> impl Iterator<Item = (u32, Glyph)> + 'a {
        let mut at = 0;
        text.chars().map(move |letter| {
            let glyph = self.glyph(letter);
            let left = at;
            at += glyph.columns + TRACKING;
            (left, glyph)
        })
    }

    /// The width of `text` asked for at `size`, in screen pixels.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        let columns = self
            .place(text)
            .last()
            .map_or(0, |(left, glyph)| left + glyph.columns);
        columns as f32 * scale_for(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_printable_letter_has_a_shape_that_fits_the_cell() {
        let font = PixelFont::built_in();
        for code in FIRST + 1..=LAST {
            let glyph = font.glyph(code as char);
            assert!((1..=5).contains(&glyph.columns), "{}", code as char);
            let solid = (0..CELL_ROWS).any(|row| {
                (0..glyph.columns).any(|column| {
                    let at = (glyph.y + row) * font.atlas.width + glyph.x + column;
                    font.atlas.rgba[at as usize * 4 + 3] > 0
                })
            });
            assert!(solid, "{} is blank", code as char);
        }
    }

    #[test]
    fn widths_add_up_and_grow_with_the_size() {
        let font = PixelFont::built_in();
        assert_eq!(font.width("", 20.0), 0.0);
        let one = font.width("A", 20.0);
        assert_eq!(font.width("AA", 20.0), one * 2.0 + 2.0);
        assert!(font.width("A", 42.0) > one);
        assert!(font.width("iii", 20.0) < font.width("MMM", 20.0));
    }

    #[test]
    fn a_letter_the_font_lacks_is_a_question_mark_not_a_crash() {
        let font = PixelFont::built_in();
        for letter in ['é', '\n', '\u{0}', '龍'] {
            assert_eq!(font.glyph(letter), font.glyph('?'));
        }
    }

    #[test]
    fn the_shipped_sizes_stay_on_whole_screen_pixels() {
        for size in [16.0, 20.0, 28.0, 36.0, 48.0, 72.0] {
            assert_eq!(scale_for(size).fract(), 0.0, "{size}");
        }
    }
}
