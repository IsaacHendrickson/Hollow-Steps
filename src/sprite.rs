//! Pixel sprite sheets: the letter grids in `assets/sprite_src/`, the atlas and description
//! built from them, and frame timing. Pure; see docs/sprites.md.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub mod anim;

/// World pixels covered by one art pixel.
pub const ART_PIXEL: f32 = 2.0;

/// Folder of the built sheets inside the assets folder.
pub const FOLDER: &str = "sprites";

/// Sheets of the interface (`tools/draw_ui.py`), which are built into the program.
const INTERFACE_SHEETS: [&str; 4] = ["font", "frames", "icons", "logo"];

/// Whether the assets folder holds a built sheet called `name`.
pub fn has_sheet(assets: &Path, name: &str) -> bool {
    assets.join(FOLDER).join(format!("{name}.ron")).is_file()
}

/// The names of the built sheets, sorted; empty without the folder.
pub fn sheet_names(assets: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(assets.join(FOLDER)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|x| x == "ron"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
        .filter(|name| !INTERFACE_SHEETS.contains(&name.as_str()))
        .collect();
    names.sort();
    names
}

/// The letter for an empty pixel; it needs no palette entry.
const EMPTY: char = '.';

/// A sheet as authored: one letter per art pixel.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetSource {
    pub size: (u32, u32),
    /// The pixel that lands on the bottom center of the hitbox.
    pub anchor: (u32, u32),
    /// Letter to "rrggbb" or "rrggbbaa".
    pub palette: BTreeMap<char, String>,
    pub animations: BTreeMap<String, SourceAnimation>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceAnimation {
    /// How long each frame shows, in milliseconds.
    pub ms: Vec<u32>,
    pub loops: bool,
    /// One string per frame, `size.1` lines of `size.0` letters.
    pub frames: Vec<String>,
}

/// The built picture: RGBA8 rows from the top, one row of frames per animation.
#[derive(Clone, Debug, PartialEq)]
pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The description saved next to the PNG.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SheetMeta {
    pub size: (u32, u32),
    pub anchor: (u32, u32),
    /// The highest row holding a solid pixel while idle (or in any frame without "idle").
    pub top: u32,
    pub animations: BTreeMap<String, Clip>,
}

/// One animation: a row of the atlas and its frame times.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    pub row: u32,
    pub ms: Vec<u32>,
    pub loops: bool,
}

impl Clip {
    pub fn seconds(&self) -> f32 {
        self.ms.iter().sum::<u32>() as f32 / 1000.0
    }

    /// The frame `age` seconds after the clip started: looping clips wrap, others hold the last.
    pub fn frame_at(&self, age: f32) -> usize {
        let total = self.seconds();
        let age = if age.is_finite() { age.max(0.0) } else { 0.0 };
        let at = if self.loops && total > 0.0 {
            age % total
        } else {
            age
        };
        let mut end = 0.0;
        for (index, ms) in self.ms.iter().enumerate() {
            end += *ms as f32 / 1000.0;
            if at < end {
                return index;
            }
        }
        self.ms.len().saturating_sub(1)
    }

    /// The frame `progress` (0 to 1) of the way through, for motions timed by gameplay.
    pub fn frame_at_progress(&self, progress: f32) -> usize {
        let progress = progress.clamp(0.0, 1.0);
        let mut once = self.clone();
        once.loops = false;
        once.frame_at(progress * once.seconds())
    }
}

impl SheetMeta {
    pub fn parse(text: &str) -> Result<Self, String> {
        let meta: Self = ron::from_str(text).map_err(|error| error.to_string())?;
        if meta.size.0 == 0 || meta.size.1 == 0 {
            return Err("frame size must be above zero".into());
        }
        if let Some((name, _)) = meta.animations.iter().find(|(_, clip)| clip.ms.is_empty()) {
            return Err(format!("animation {name:?} has no frames"));
        }
        Ok(meta)
    }

    pub fn to_ron(&self) -> Result<String, String> {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())
            .map(|text| text + "\n")
            .map_err(|error| error.to_string())
    }

    /// The atlas size that holds every frame this description names.
    pub fn atlas_size(&self) -> (u32, u32) {
        let columns = self.animations.values().map(|c| c.ms.len()).max();
        let rows = self.animations.values().map(|c| c.row + 1).max();
        (
            self.size.0 * columns.unwrap_or(0) as u32,
            self.size.1 * rows.unwrap_or(0),
        )
    }

    /// The atlas rectangle `(x, y, width, height)` of one frame.
    pub fn frame_rect(&self, clip: &Clip, frame: usize) -> (u32, u32, u32, u32) {
        let (width, height) = self.size;
        (frame as u32 * width, clip.row * height, width, height)
    }
}

impl SheetSource {
    pub fn parse(text: &str) -> Result<Self, String> {
        let source: Self = ron::from_str(text).map_err(|error| error.to_string())?;
        source.validate()?;
        Ok(source)
    }

    fn validate(&self) -> Result<(), String> {
        let (width, height) = self.size;
        if width == 0 || height == 0 || width > 256 || height > 256 {
            return Err("size must be 1 to 256".into());
        }
        if self.anchor.0 > width || self.anchor.1 > height {
            return Err("anchor must be inside the frame".into());
        }
        for (letter, color) in &self.palette {
            if *letter == EMPTY || letter.is_whitespace() {
                return Err(format!("palette letter {letter:?} is reserved"));
            }
            parse_color(color).ok_or_else(|| format!("palette {letter:?}: bad color {color:?}"))?;
        }
        if self.animations.is_empty() {
            return Err("no animations".into());
        }
        for (name, animation) in &self.animations {
            if animation.frames.is_empty() || animation.frames.len() != animation.ms.len() {
                return Err(format!("{name}: needs one time per frame"));
            }
            if animation.ms.contains(&0) {
                return Err(format!("{name}: frame times must be above zero"));
            }
            for (index, frame) in animation.frames.iter().enumerate() {
                self.validate_frame(frame)
                    .map_err(|error| format!("{name} frame {index}: {error}"))?;
            }
        }
        Ok(())
    }

    fn validate_frame(&self, frame: &str) -> Result<(), String> {
        let (width, height) = self.size;
        let mut rows = 0;
        for row in frame_rows(frame) {
            rows += 1;
            if row.chars().count() != width as usize {
                return Err(format!("row {rows} is not {width} letters"));
            }
            if let Some(letter) = row
                .chars()
                .find(|c| *c != EMPTY && !self.palette.contains_key(c))
            {
                return Err(format!(
                    "row {rows}: letter {letter:?} is not in the palette"
                ));
            }
        }
        if rows != height {
            return Err(format!("has {rows} rows, not {height}"));
        }
        Ok(())
    }

    /// The description and picture of a source that passed `parse`. Animations take atlas
    /// rows in name order, so the same source always builds the same sheet.
    pub fn build(&self) -> (SheetMeta, Atlas) {
        let height = self.size.1;
        let animations = self.animations.iter().enumerate();
        let animations: BTreeMap<String, Clip> = animations
            .map(|(row, (name, animation))| {
                let clip = Clip {
                    row: row as u32,
                    ms: animation.ms.clone(),
                    loops: animation.loops,
                };
                (name.clone(), clip)
            })
            .collect();
        let mut meta = SheetMeta {
            size: self.size,
            anchor: self.anchor,
            top: height,
            animations,
        };
        let (atlas_width, atlas_height) = meta.atlas_size();
        let mut rgba = vec![0; (atlas_width * atlas_height * 4) as usize];
        let has_idle = self.animations.contains_key("idle");
        for (name, animation) in &self.animations {
            let clip = &meta.animations[name];
            for (index, frame) in animation.frames.iter().enumerate() {
                let (left, top, ..) = meta.frame_rect(clip, index);
                for (y, row) in frame_rows(frame).enumerate() {
                    for (x, letter) in row.chars().enumerate() {
                        let Some(color) = self.palette.get(&letter).and_then(|c| parse_color(c))
                        else {
                            continue;
                        };
                        let at = ((top + y as u32) * atlas_width + left + x as u32) as usize * 4;
                        rgba[at..at + 4].copy_from_slice(&color);
                        if color[3] == 255 && (!has_idle || name == "idle") {
                            meta.top = meta.top.min(y as u32);
                        }
                    }
                }
            }
        }
        let atlas = Atlas {
            width: atlas_width,
            height: atlas_height,
            rgba,
        };
        (meta, atlas)
    }
}

/// The non-blank lines of a frame string, so it can open and close on its own lines.
fn frame_rows(frame: &str) -> impl Iterator<Item = &str> {
    frame.lines().map(str::trim).filter(|line| !line.is_empty())
}

fn parse_color(text: &str) -> Option<[u8; 4]> {
    if !text.is_ascii() || (text.len() != 6 && text.len() != 8) {
        return None;
    }
    let mut color = [255; 4];
    for (index, channel) in color.iter_mut().take(text.len() / 2).enumerate() {
        *channel = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(color)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r##"(
        size: (2, 2),
        anchor: (1, 2),
        palette: { '#': "010203", 'g': "0a0b0c40" },
        animations: {
            "idle": (ms: [100, 300], loops: true, frames: ["
                ..
                ##
            ", "
                g.
                ##
            "]),
            "hit": (ms: [50], loops: false, frames: ["
                #.
                ..
            "]),
        },
    )"##;

    #[test]
    fn a_source_builds_one_atlas_row_per_animation_in_name_order() {
        let (meta, atlas) = SheetSource::parse(SOURCE).unwrap().build();
        assert_eq!(meta.animations["hit"].row, 0);
        assert_eq!(meta.animations["idle"].row, 1);
        assert_eq!((atlas.width, atlas.height), (4, 4));
        assert_eq!(meta.atlas_size(), (4, 4));
        // "hit" starts at the top left; idle's second frame has the see-through pixel.
        assert_eq!(&atlas.rgba[0..4], &[1, 2, 3, 255]);
        let glow = (2 * 4 + 2) * 4;
        assert_eq!(&atlas.rgba[glow..glow + 4], &[10, 11, 12, 64]);
        // Only idle's solid pixels set the top; its faint one does not.
        assert_eq!(meta.top, 1);
        assert_eq!(SheetMeta::parse(&meta.to_ron().unwrap()).unwrap(), meta);
    }

    #[test]
    fn looping_clips_wrap_and_others_hold_their_last_frame() {
        let mut clip = Clip {
            row: 0,
            ms: vec![100, 300],
            loops: true,
        };
        for (age, frame) in [(0.0, 0), (0.05, 0), (0.15, 1), (0.45, 0), (-1.0, 0)] {
            assert_eq!(clip.frame_at(age), frame, "age {age}");
        }
        clip.loops = false;
        assert_eq!(clip.frame_at(9.0), 1);
        assert_eq!(clip.frame_at_progress(0.0), 0);
        assert_eq!(clip.frame_at_progress(0.5), 1);
        assert_eq!(clip.frame_at_progress(1.0), 1);
        clip.loops = true;
        assert_eq!(clip.frame_at_progress(1.0), 1, "the end never wraps");
    }

    #[test]
    fn built_sheets_are_listed_by_name_and_a_missing_folder_lists_none() {
        let root = std::env::temp_dir().join(format!("hollow-steps-sheets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert!(sheet_names(&root).is_empty());
        std::fs::create_dir_all(root.join(FOLDER)).unwrap();
        for file in ["b.ron", "a.ron", "a.png", "notes.txt"] {
            std::fs::write(root.join(FOLDER).join(file), "").unwrap();
        }
        assert_eq!(sheet_names(&root), ["a", "b"]);
        assert!(has_sheet(&root, "a"));
        assert!(!has_sheet(&root, "notes"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn mistakes_in_a_source_are_named() {
        for (from, to, message) in [
            ("..\n", "...\n", "not 2 letters"),
            ("g.", "q.", "not in the palette"),
            ("[100, 300]", "[100]", "one time per frame"),
            ("[50]", "[0]", "above zero"),
            ("anchor: (1, 2)", "anchor: (9, 2)", "anchor"),
            ("010203", "01020", "bad color"),
        ] {
            let broken = SOURCE.replacen(from, to, 1);
            assert_ne!(broken, SOURCE, "{from}");
            let error = SheetSource::parse(&broken).unwrap_err();
            assert!(error.contains(message), "{from} -> {to}: {error}");
        }
    }
}
