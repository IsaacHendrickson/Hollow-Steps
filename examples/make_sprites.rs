//! Builds `assets/sprites/<name>.png` and `.ron` from every `assets/sprite_src/<name>.ron`,
//! plus an enlarged contact sheet of each in `shots/`. Needs no window. See docs/sprites.md.
//!
//!     cargo run --example make_sprites

use std::path::Path;

use hollow_steps::sprite::{Atlas, SheetSource};
use macroquad::prelude::Image;

/// Contact sheets are drawn this much larger, over the cave's middle color.
const CONTACT_SCALE: u32 = 6;
const CONTACT_BACKDROP: [u8; 4] = [0x4a, 0x5a, 0x92, 255];

fn main() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sources = root.join("assets/sprite_src");
    let (sheets, shots) = (root.join("assets/sprites"), root.join("shots"));
    for folder in [&sheets, &shots] {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    let entries = std::fs::read_dir(&sources).map_err(|e| format!("{}: {e}", sources.display()))?;
    let mut paths: Vec<_> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|x| x == "ron"))
        .collect();
    paths.sort();
    for path in paths {
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| format!("{}: unreadable name", path.display()))?;
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
        let source = SheetSource::parse(&text).map_err(|e| format!("{name}: {e}"))?;
        let (meta, atlas) = source.build();
        let description = format!(
            "// Built from assets/sprite_src/{name}.ron by `cargo run --example make_sprites`.\n{}",
            meta.to_ron()?
        );
        std::fs::write(sheets.join(format!("{name}.ron")), description)
            .map_err(|e| format!("{name}: {e}"))?;
        save_png(&atlas, &sheets.join(format!("{name}.png")))?;
        save_png(&contact(&atlas), &shots.join(format!("sprites_{name}.png")))?;
        println!("{name}: {} animations", meta.animations.len());
    }
    Ok(())
}

/// The atlas enlarged and laid over an opaque backdrop.
fn contact(atlas: &Atlas) -> Atlas {
    let (width, height) = (atlas.width * CONTACT_SCALE, atlas.height * CONTACT_SCALE);
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let at = ((y / CONTACT_SCALE) * atlas.width + x / CONTACT_SCALE) as usize * 4;
            let pixel = &atlas.rgba[at..at + 4];
            let alpha = u32::from(pixel[3]);
            for (channel, under) in CONTACT_BACKDROP.iter().take(3).enumerate() {
                let mixed = u32::from(pixel[channel]) * alpha + u32::from(*under) * (255 - alpha);
                rgba.push((mixed / 255) as u8);
            }
            rgba.push(255);
        }
    }
    Atlas {
        width,
        height,
        rgba,
    }
}

/// `Image::export_png` reads rows bottom-up, so they are handed to it that way round.
fn save_png(atlas: &Atlas, path: &Path) -> Result<(), String> {
    let too_big = || format!("{}: picture is too large", path.display());
    let image = Image {
        width: u16::try_from(atlas.width).map_err(|_| too_big())?,
        height: u16::try_from(atlas.height).map_err(|_| too_big())?,
        bytes: atlas
            .rgba
            .chunks_exact(atlas.width as usize * 4)
            .rev()
            .flatten()
            .copied()
            .collect(),
    };
    image.export_png(path.to_str().ok_or("path is not text")?);
    Ok(())
}
