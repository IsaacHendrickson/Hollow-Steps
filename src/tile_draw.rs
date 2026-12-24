//! Macroquad side of the terrain tiles: loads `assets/tiles/`, recolors a set for a room's
//! look and draws `terrain_tiles` pieces, in play and (through a mapping) on the editor canvas.

use std::collections::{BTreeMap, HashMap};

use hollow_steps::assets;
use hollow_steps::sprite::{SheetMeta, SheetSource, ART_PIXEL};
use hollow_steps::terrain_style::{Look, TerrainStyle};
use hollow_steps::terrain_styles::TerrainStyles;
use hollow_steps::terrain_tiles::{recolor, TileQuad, FALLBACK_SET, FOLDER, REQUIRED};
use macroquad::prelude::*;

/// Recolored textures kept before they are dropped and rebuilt (color dragging makes many).
const MAX_TEXTURES: usize = 32;

type Key = (String, [u8; 12]);

/// The tile sets by preset name, and the textures built from them so far.
pub struct TileSheets {
    sets: BTreeMap<String, SheetSource>,
    textures: HashMap<Key, (SheetMeta, Texture2D)>,
}

fn load_sets() -> Result<BTreeMap<String, SheetSource>, String> {
    let folder = assets::assets_root().join(FOLDER);
    let entries = std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut sets = BTreeMap::new();
    for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
        let (Some(name), Some("ron")) = (
            path.file_stem().and_then(|s| s.to_str()),
            path.extension().and_then(|s| s.to_str()),
        ) else {
            continue;
        };
        let fail = |e: String| format!("{}: {e}", path.display());
        let text = std::fs::read_to_string(&path).map_err(|e| fail(e.to_string()))?;
        let set = SheetSource::parse(&text).map_err(fail)?;
        if let Some(missing) = REQUIRED.iter().find(|t| !set.animations.contains_key(**t)) {
            return Err(fail(format!("no tile {missing:?}")));
        }
        sets.insert(name.to_owned(), set);
    }
    if !sets.contains_key(FALLBACK_SET) {
        return Err(format!("{}: no {FALLBACK_SET}.ron", folder.display()));
    }
    Ok(sets)
}

impl TileSheets {
    /// The sets on disk. Without usable ones the terrain is drawn as shapes, and the reason
    /// comes back to be shown.
    pub fn load() -> (Self, Option<String>) {
        let (sets, error) = match load_sets() {
            Ok(sets) => (sets, None),
            Err(error) => (BTreeMap::new(), Some(error)),
        };
        let textures = HashMap::new();
        (Self { sets, textures }, error)
    }

    pub fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    /// The texture for a room of `preset` drawn with `look`.
    fn texture(
        &mut self,
        preset: &str,
        look: &Look,
        styles: &TerrainStyles,
    ) -> Option<&(SheetMeta, Texture2D)> {
        let name = if self.sets.contains_key(preset) {
            preset
        } else {
            FALLBACK_SET
        };
        let set = self.sets.get(name)?;
        let p = &look.palette;
        let mut colors = [0; 12];
        for (index, (r, g, b)) in [p.fill, p.edge, p.highlight, p.accent]
            .into_iter()
            .enumerate()
        {
            for (channel, part) in [r, g, b].into_iter().enumerate() {
                colors[index * 3 + channel] = (part * 255.0).round() as u8;
            }
        }
        let key = (name.to_owned(), colors);
        if !self.textures.contains_key(&key) {
            let base = styles
                .preset(name)
                .map_or_else(TerrainStyle::default, |preset| TerrainStyle {
                    fill: preset.fill,
                    edge: preset.edge,
                    highlight: preset.highlight,
                    accent: preset.accent,
                    ..TerrainStyle::default()
                });
            let (meta, atlas) = recolor(set, &base, p).build();
            let texture =
                Texture2D::from_rgba8(atlas.width as u16, atlas.height as u16, &atlas.rgba);
            texture.set_filter(FilterMode::Nearest);
            if self.textures.len() >= MAX_TEXTURES {
                self.textures.clear();
            }
            self.textures.insert(key.clone(), (meta, texture));
        }
        self.textures.get(&key)
    }

    /// Draws the pieces through `screen` (world point to drawn point), skipping what lies
    /// outside `view`.
    pub fn draw(
        &mut self,
        quads: &[TileQuad],
        preset: &str,
        look: &Look,
        styles: &TerrainStyles,
        view: Rect,
        screen: impl Fn(Vec2) -> Vec2,
    ) {
        let Some((meta, texture)) = self.texture(preset, look, styles) else {
            return;
        };
        for quad in quads.iter().filter(|q| q.to.overlaps(&view)) {
            let Some(clip) = meta.animations.get(quad.tile) else {
                continue;
            };
            let (x, y, ..) = meta.frame_rect(clip, 0);
            let from = screen(quad.to.point());
            let to = screen(vec2(quad.to.right(), quad.to.bottom()));
            draw_texture_ex(
                texture,
                from.x,
                from.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(to - from),
                    source: Some(Rect::new(
                        x as f32 + quad.from.0,
                        y as f32 + quad.from.1,
                        quad.to.w / ART_PIXEL,
                        quad.to.h / ART_PIXEL,
                    )),
                    ..Default::default()
                },
            );
        }
    }
}
