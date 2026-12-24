//! Where the terrain tiles go: a list of pieces of 16x16 tiles, clipped to the solid
//! rectangles. Pure; `tile_sheets` draws it. The solids, the boundary slabs and the open
//! edges are `terrain_style`'s, so tiles never change what collides.

use macroquad::math::Rect;

use crate::room::{Exit, RoomId};
use crate::sprite::{SheetSource, ART_PIXEL};
use crate::terrain_style::{
    exposure, room_solids, solid_seed, Look, Rgb, RoomInputs, TerrainStyle,
};

/// Art pixels along one side of a tile, and the world pixels it covers.
pub const TILE_ART: f32 = 16.0;
pub const TILE_WORLD: f32 = TILE_ART * ART_PIXEL;
/// Folder of the tile sets inside the assets folder, and the set a preset without its own uses.
pub const FOLDER: &str = "tiles";
pub const FALLBACK_SET: &str = "stone";

const FILLS: [&str; 4] = ["fill0", "fill1", "fill2", "fill3"];
const TOPS: [&str; 3] = ["top0", "top1", "top2"];
const UNDERS: [&str; 2] = ["under0", "under1"];

const PLANTS: [&str; 3] = ["plant0", "plant1", "plant2"];
const HANGS: [&str; 2] = ["hang0", "hang1"];
/// How far plants and hanging rock stand off a surface, in art pixels.
const DECOR_ART: f32 = 3.0;
/// The share of 32 px stretches that grow a plant, and that hang rock.
const PLANT_CHANCE: f32 = 0.4;
const HANG_CHANCE: f32 = 0.3;

/// Every tile a set must hold.
pub const REQUIRED: [&str; 20] = [
    "plant0",
    "plant1",
    "plant2",
    "hang0",
    "hang1",
    "fill0",
    "fill1",
    "fill2",
    "fill3",
    "top0",
    "top1",
    "top2",
    "under0",
    "under1",
    "left",
    "right",
    "top_left",
    "top_right",
    "bottom_left",
    "bottom_right",
];

/// One piece of a tile: the part starting `from` art pixels into the tile, drawn at `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileQuad {
    pub tile: &'static str,
    pub from: (f32, f32),
    pub to: Rect,
}

/// A number from 0 up to 1 for one cell of one solid.
fn roll(seed: u64, column: usize, row: usize, salt: u64) -> f32 {
    let key = seed ^ ((column as u64) << 32) ^ ((row as u64) << 16) ^ salt;
    crate::particles::Rng::new(key).unit()
}

/// Which fill a cell gets: mostly plain, with the preset's speckle and crack densities
/// deciding how often the marked ones turn up.
fn fill_tile(pick: f32, look: &Look) -> &'static str {
    let cracked = (0.06 * look.crack_density).clamp(0.0, 0.4);
    let speckled = (0.3 * look.speckle_density).clamp(0.0, 0.55);
    if pick < cracked {
        FILLS[3]
    } else if pick < cracked + speckled / 2.0 {
        FILLS[2]
    } else if pick < cracked + speckled {
        FILLS[1]
    } else {
        FILLS[0]
    }
}

fn pick<'a>(set: &[&'a str], value: f32) -> &'a str {
    set[((value * set.len() as f32) as usize).min(set.len() - 1)]
}

/// Lays a strip of tiles from `start` to `end` along x. `at_bottom` shows the bottom rows of
/// each tile (undersides) instead of the top rows.
#[allow(clippy::too_many_arguments)]
fn row_of(
    out: &mut Vec<TileQuad>,
    set: &[&'static str],
    seed: u64,
    salt: u64,
    (start, end): (f32, f32),
    y: f32,
    height: f32,
    at_bottom: bool,
) {
    let mut x = start;
    let mut column = 0;
    while x < end - 0.01 {
        let width = TILE_WORLD.min(end - x);
        let from_y = if at_bottom {
            TILE_ART - height / ART_PIXEL
        } else {
            0.0
        };
        out.push(TileQuad {
            tile: pick(set, roll(seed, column, 0, salt)),
            from: (0.0, from_y),
            to: Rect::new(x, y, width, height),
        });
        x += TILE_WORLD;
        column += 1;
    }
}

fn fills(rect: Rect, seed: u64, look: &Look, out: &mut Vec<TileQuad>) {
    let columns = (rect.w / TILE_WORLD).ceil() as usize;
    let rows = (rect.h / TILE_WORLD).ceil() as usize;
    for row in 0..rows {
        for column in 0..columns {
            let x = rect.x + column as f32 * TILE_WORLD;
            let y = rect.y + row as f32 * TILE_WORLD;
            out.push(TileQuad {
                tile: fill_tile(roll(seed, column, row, 1), look),
                from: (0.0, 0.0),
                to: Rect::new(
                    x,
                    y,
                    TILE_WORLD.min(rect.right() - x),
                    TILE_WORLD.min(rect.bottom() - y),
                ),
            });
        }
    }
}

/// A corner tile, clipped to the solid from the corner it belongs to.
fn corner(rect: Rect, tile: &'static str, right: bool, bottom: bool) -> TileQuad {
    let (width, height) = (rect.w.min(TILE_WORLD), rect.h.min(TILE_WORLD));
    TileQuad {
        tile,
        from: (
            if right {
                TILE_ART - width / ART_PIXEL
            } else {
                0.0
            },
            if bottom {
                TILE_ART - height / ART_PIXEL
            } else {
                0.0
            },
        ),
        to: Rect::new(
            if right { rect.right() - width } else { rect.x },
            if bottom {
                rect.bottom() - height
            } else {
                rect.y
            },
            width,
            height,
        ),
    }
}

/// Whether the two share more than an edge.
fn covers(a: &Rect, b: &Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

/// Drops the plants and hanging rock within a tile of a hazard, so neither reads as part of it.
fn clear_of_hazards(quads: &mut Vec<TileQuad>, hazards: &[Rect]) {
    quads.retain(|quad| {
        let decor = quad.tile.starts_with("plant") || quad.tile.starts_with("hang");
        !decor
            || !hazards.iter().any(|h| {
                let near = Rect::new(
                    h.x - TILE_WORLD,
                    h.y - TILE_WORLD,
                    h.w + 2.0 * TILE_WORLD,
                    h.h + 2.0 * TILE_WORLD,
                );
                covers(&near, &quad.to)
            })
    });
}

/// Plants on the open tops (where the look has moss) and rock under the open undersides. They
/// stand just outside the solid, only to look at: nothing is added where another solid or an
/// exit is in the way.
#[allow(clippy::too_many_arguments)]
fn decorate(
    out: &mut Vec<TileQuad>,
    set: &[&'static str],
    seed: u64,
    salt: u64,
    chance: f32,
    (start, end): (f32, f32),
    y: f32,
    from_y: f32,
    keep_clear: &[Rect],
) {
    let mut x = start;
    let mut column = 0;
    while x < end - 0.01 {
        let to = Rect::new(x, y, TILE_WORLD.min(end - x), DECOR_ART * ART_PIXEL);
        if roll(seed, column, 1, salt) < chance && !keep_clear.iter().any(|r| covers(r, &to)) {
            out.push(TileQuad {
                tile: pick(set, roll(seed, column, 2, salt)),
                from: (0.0, from_y),
                to,
            });
        }
        x += TILE_WORLD;
        column += 1;
    }
}

/// The tiles of a whole room, back to front (all fills before all edges), and whether they
/// include the boundary slabs.
pub fn build(inputs: &RoomInputs, look: &Look) -> (Vec<TileQuad>, bool) {
    let (solids, ground) = room_solids(inputs, look);
    let cover: Vec<Rect> = ground.into_iter().collect();
    let mut back = Vec::new();
    let mut edges = Vec::new();
    let mut decor = Vec::new();
    let mut keep_clear: Vec<Rect> = inputs
        .exits
        .iter()
        .map(|exit| exit.zone(inputs.bounds))
        .collect();
    keep_clear.extend_from_slice(&solids);
    for (index, rect) in solids.iter().copied().enumerate() {
        let sound = [rect.x, rect.y, rect.w, rect.h]
            .iter()
            .all(|value| value.is_finite());
        if !sound || rect.w <= 0.0 || rect.h <= 0.0 {
            continue;
        }
        let seed = solid_seed(inputs.room, &rect, look.palette.seed_offset);
        fills(rect, seed, look, &mut back);
        let open = exposure(&solids, index, &cover);
        let band = rect.h.min(TILE_WORLD);
        for span in &open.bottom {
            let ends = (span.start, span.end);
            let y = rect.bottom() - band;
            row_of(&mut edges, &UNDERS, seed, 3, ends, y, band, true);
        }
        let width = rect.w.min(TILE_WORLD);
        for (spans, tile, x, from_x) in [
            (&open.left, "left", rect.x, 0.0),
            (
                &open.right,
                "right",
                rect.right() - width,
                TILE_ART - width / ART_PIXEL,
            ),
        ] {
            for span in spans {
                let mut y = span.start;
                while y < span.end - 0.01 {
                    edges.push(TileQuad {
                        tile,
                        from: (from_x, 0.0),
                        to: Rect::new(x, y, width, TILE_WORLD.min(span.end - y)),
                    });
                    y += TILE_WORLD;
                }
            }
        }
        for span in &open.top {
            let ends = (span.start, span.end);
            row_of(&mut edges, &TOPS, seed, 2, ends, rect.y, band, false);
        }
        if look.palette.moss {
            for span in &open.top {
                let ends = (span.start, span.end);
                let y = rect.y - DECOR_ART * ART_PIXEL;
                let from = TILE_ART - DECOR_ART;
                decorate(
                    &mut decor,
                    &PLANTS,
                    seed,
                    4,
                    PLANT_CHANCE,
                    ends,
                    y,
                    from,
                    &keep_clear,
                );
            }
        }
        for span in &open.bottom {
            let ends = (span.start, span.end);
            let y = rect.bottom();
            decorate(
                &mut decor,
                &HANGS,
                seed,
                5,
                HANG_CHANCE,
                ends,
                y,
                0.0,
                &keep_clear,
            );
        }
        // A corner is drawn only where both edges are open right up to it.
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        let top_left = open.top.iter().any(|s| near(s.start, rect.x))
            && open.left.iter().any(|s| near(s.start, rect.y));
        let top_right = open.top.iter().any(|s| near(s.end, rect.right()))
            && open.right.iter().any(|s| near(s.start, rect.y));
        let bottom_left = open.bottom.iter().any(|s| near(s.start, rect.x))
            && open.left.iter().any(|s| near(s.end, rect.bottom()));
        let bottom_right = open.bottom.iter().any(|s| near(s.end, rect.right()))
            && open.right.iter().any(|s| near(s.end, rect.bottom()));
        for (wanted, tile, right, bottom) in [
            (top_left, "top_left", false, false),
            (top_right, "top_right", true, false),
            (bottom_left, "bottom_left", false, true),
            (bottom_right, "bottom_right", true, true),
        ] {
            if wanted {
                edges.push(corner(rect, tile, right, bottom));
            }
        }
    }
    back.append(&mut edges);
    back.append(&mut decor);
    (back, ground.is_none())
}

/// `set` recolored for a room: each of the four look colors that differs from `base` (the
/// catalog colors of the preset the set belongs to) replaces the letters that come from it, so
/// an untouched preset keeps the set's own colors exactly.
pub fn recolor(set: &SheetSource, base: &TerrainStyle, wanted: &TerrainStyle) -> SheetSource {
    let mix = |a: Rgb, b: Rgb, t: f32| {
        (
            a.0 + (b.0 - a.0) * t,
            a.1 + (b.1 - a.1) * t,
            a.2 + (b.2 - a.2) * t,
        )
    };
    let hex = |color: Rgb| {
        let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!(
            "{:02x}{:02x}{:02x}",
            byte(color.0),
            byte(color.1),
            byte(color.2)
        )
    };
    let mut out = set.clone();
    let mut put = |letter: char, color: Rgb| {
        out.palette.insert(letter, hex(color));
    };
    let (fill, lit) = (wanted.fill, wanted.highlight);
    if fill != base.fill {
        put('f', fill);
    }
    if fill != base.fill || lit != base.highlight {
        put('s', mix(fill, lit, 0.07));
        put('h', lit);
        put('m', mix(fill, lit, 0.42));
        put('l', mix(fill, lit, 0.18));
    }
    if wanted.edge != base.edge {
        put('e', wanted.edge);
    }
    if wanted.accent != base.accent {
        put('a', wanted.accent);
        put('t', mix(wanted.accent, (1.0, 1.0, 1.0), 0.55));
    }
    out
}

/// What a cached tile list was built from.
#[derive(Clone, Debug, PartialEq)]
struct Key {
    room: RoomId,
    bounds: Rect,
    floor_y: f32,
    exits: Vec<Exit>,
    solids: Vec<Rect>,
    hazards: Vec<Rect>,
    look: Look,
}

/// The last tile list; rebuilt only when its room, terrain or look change.
#[derive(Debug, Default)]
pub struct TileLook {
    key: Option<Key>,
    quads: Vec<TileQuad>,
    boundary: bool,
}

impl TileLook {
    /// The room's tiles and whether they include the boundary slabs. Plants and hanging rock
    /// stay a tile clear of `hazards`.
    pub fn room_tiles(
        &mut self,
        inputs: &RoomInputs,
        hazards: &[Rect],
        look: &Look,
    ) -> (&[TileQuad], bool) {
        let unchanged = self.key.as_ref().is_some_and(|k| {
            k.room == inputs.room
                && k.bounds == inputs.bounds
                && k.floor_y == inputs.floor_y
                && k.exits == inputs.exits
                && k.solids == inputs.solids
                && k.hazards == hazards
                && k.look == *look
        });
        if !unchanged {
            (self.quads, self.boundary) = build(inputs, look);
            clear_of_hazards(&mut self.quads, hazards);
            self.key = Some(Key {
                room: inputs.room,
                bounds: inputs.bounds,
                floor_y: inputs.floor_y,
                exits: inputs.exits.to_vec(),
                solids: inputs.solids.to_vec(),
                hazards: hazards.to_vec(),
                look: *look,
            });
        }
        (&self.quads, self.boundary)
    }
}

#[cfg(test)]
mod tests;
