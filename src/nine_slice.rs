//! Cuts a small square frame into nine pieces and lays them over a rectangle of any size:
//! the corners keep their size and the edges and middle stretch. Pure; `ui_draw` draws it.

use macroquad::math::Rect;

/// The `(source, destination)` pieces of a `frame` pixel square with `border` pixels of edge,
/// each source pixel `pixel` screen pixels. A destination too small for two borders gets
/// smaller corners; pieces with nothing in them are left out.
pub fn pieces(frame: f32, border: f32, pixel: f32, dest: Rect) -> Vec<(Rect, Rect)> {
    let edge = (border * pixel)
        .min(dest.w / 2.0)
        .min(dest.h / 2.0)
        .max(0.0);
    let cut = edge / pixel;
    let source = [
        (0.0, cut),
        (border, frame - 2.0 * border),
        (frame - cut, cut),
    ];
    let across = |start: f32, length: f32| {
        [
            (start, edge),
            (start + edge, length - 2.0 * edge),
            (start + length - edge, edge),
        ]
    };
    let mut pieces = Vec::with_capacity(9);
    for (row, (y, h)) in across(dest.y, dest.h).into_iter().enumerate() {
        for (column, (x, w)) in across(dest.x, dest.w).into_iter().enumerate() {
            if w > 0.0 && h > 0.0 {
                let ((sx, sw), (sy, sh)) = (source[column], source[row]);
                pieces.push((Rect::new(sx, sy, sw, sh), Rect::new(x, y, w, h)));
            }
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(rects: impl Iterator<Item = Rect>) -> f32 {
        rects.map(|r| r.w * r.h).sum()
    }

    #[test]
    fn the_pieces_cover_the_destination_and_corners_keep_their_size() {
        let dest = Rect::new(10.0, 20.0, 100.0, 48.0);
        let pieces = pieces(12.0, 4.0, 2.0, dest);
        assert_eq!(pieces.len(), 9);
        assert_eq!(area(pieces.iter().map(|p| p.1)), 100.0 * 48.0);
        assert_eq!(pieces[0].1, Rect::new(10.0, 20.0, 8.0, 8.0));
        assert_eq!(pieces[8].0, Rect::new(8.0, 8.0, 4.0, 4.0));
    }

    #[test]
    fn a_small_destination_shrinks_the_corners_instead_of_overlapping() {
        let dest = Rect::new(0.0, 0.0, 12.0, 12.0);
        let small = pieces(12.0, 4.0, 2.0, dest);
        assert_eq!(small.len(), 4);
        assert_eq!(area(small.iter().map(|p| p.1)), 144.0);
        assert!(pieces(12.0, 4.0, 2.0, Rect::new(0.0, 0.0, 0.0, 30.0)).is_empty());
    }
}
