//! Pieces of a sheet laid over a room's rectangles: the draw list behind the hazards, puzzle
//! pieces, platforms and locked ways. A piece is cut off at the rectangle's edges and never
//! stretched, so what is drawn is what the rules hit or stand on. The list is pure; `paint`
//! is the only drawing.

use hollow_steps::sprite::ART_PIXEL;
use hollow_steps::terrain_style::Rgb;
use macroquad::prelude::*;

use crate::sprite_draw::Sprites;

/// One thing to draw.
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    /// The `source` art pixels of a frame over `dest` (world pixels).
    Piece {
        sheet: &'static str,
        clip: &'static str,
        frame: usize,
        source: Rect,
        dest: Rect,
        tint: Rgb,
        alpha: f32,
    },
    /// A flat rectangle.
    Fill { dest: Rect, color: Rgb, alpha: f32 },
}

pub const WHITE_TINT: Rgb = (1.0, 1.0, 1.0);

/// What to lay: a frame of a sheet and the size of the art used, from its top left.
#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub sheet: &'static str,
    pub clip: &'static str,
    pub frame: usize,
    pub size: (f32, f32),
    pub tint: Rgb,
    pub alpha: f32,
}

impl Tile {
    pub fn new(sheet: &'static str, clip: &'static str, width: f32, height: f32) -> Self {
        Self {
            sheet,
            clip,
            frame: 0,
            size: (width, height),
            tint: WHITE_TINT,
            alpha: 1.0,
        }
    }

    pub fn frame(mut self, frame: usize) -> Self {
        self.frame = frame;
        self
    }

    pub fn tint(mut self, tint: Rgb) -> Self {
        self.tint = tint;
        self
    }

    fn piece(&self, source: Rect, dest: Rect) -> Draw {
        Draw::Piece {
            sheet: self.sheet,
            clip: self.clip,
            frame: self.frame,
            source,
            dest,
            tint: self.tint,
            alpha: self.alpha,
        }
    }

    /// The tile repeated over `area` from its top left, or from its right or bottom edge when
    /// `from_right` or `from_bottom`, so the part that matters is the part that is whole.
    pub fn over(&self, area: Rect, from_right: bool, from_bottom: bool) -> Vec<Draw> {
        let (width, height) = (self.size.0 * ART_PIXEL, self.size.1 * ART_PIXEL);
        let mut draws = Vec::new();
        if area.w <= 0.0 || area.h <= 0.0 || width <= 0.0 || height <= 0.0 {
            return draws;
        }
        let spans = |length: f32, step: f32, from_end: bool| {
            let count = (length / step).ceil() as usize;
            (0..count).map(move |i| {
                let (from, to) = (step * i as f32, (step * (i + 1) as f32).min(length));
                if from_end {
                    // Where it lands, and how much of the tile's start is cut away.
                    (length - to, to - from, step - (to - from))
                } else {
                    (from, to - from, 0.0)
                }
            })
        };
        for (y, h, cut_y) in spans(area.h, height, from_bottom) {
            for (x, w, cut_x) in spans(area.w, width, from_right) {
                let source = Rect::new(
                    cut_x / ART_PIXEL,
                    cut_y / ART_PIXEL,
                    w / ART_PIXEL,
                    h / ART_PIXEL,
                );
                draws.push(self.piece(source, Rect::new(area.x + x, area.y + y, w, h)));
            }
        }
        draws
    }
}

pub fn fill(dest: Rect, color: Rgb, alpha: f32) -> Draw {
    Draw::Fill { dest, color, alpha }
}

fn color((r, g, b): Rgb, alpha: f32) -> Color {
    Color::new(r, g, b, alpha)
}

/// Draws the list in order, skipping what is off `view`.
pub fn paint(draws: &[Draw], sprites: &Sprites, view: Rect) {
    let near = Rect::new(view.x - 64.0, view.y - 64.0, view.w + 128.0, view.h + 128.0);
    for draw in draws {
        match draw {
            Draw::Fill {
                dest,
                color: c,
                alpha,
            } => {
                if near.overlaps(dest) {
                    draw_rectangle(dest.x, dest.y, dest.w, dest.h, color(*c, *alpha));
                }
            }
            Draw::Piece {
                sheet,
                clip,
                frame,
                source,
                dest,
                tint,
                alpha,
            } => {
                let found = sprites
                    .get(sheet)
                    .and_then(|sheet| Some((sheet, sheet.meta.animations.get(*clip)?)));
                if let Some((sheet, clip)) = found {
                    if near.overlaps(dest) {
                        sheet.part(clip, *frame, *source, *dest, color(*tint, *alpha));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_cover_the_rectangle_exactly_and_are_never_stretched() {
        let tile = Tile::new("a", "idle", 16.0, 8.0);
        for (from_right, from_bottom) in [(false, false), (true, true)] {
            let area = Rect::new(10.0, 20.0, 80.0, 24.0);
            let draws = tile.over(area, from_right, from_bottom);
            let mut covered = 0.0;
            for draw in &draws {
                let Draw::Piece { source, dest, .. } = draw else {
                    panic!("{draw:?}");
                };
                assert_eq!(dest.size(), source.size() * ART_PIXEL);
                assert!(dest.x >= area.x && dest.right() <= area.right());
                assert!(dest.y >= area.y && dest.bottom() <= area.bottom());
                assert!(source.x >= 0.0 && source.right() <= 16.0);
                assert!(source.y >= 0.0 && source.bottom() <= 8.0);
                covered += dest.w * dest.h;
            }
            assert_eq!(covered, area.w * area.h);
        }
        assert!(tile
            .over(Rect::new(0.0, 0.0, 0.0, 8.0), false, false)
            .is_empty());
    }
}
