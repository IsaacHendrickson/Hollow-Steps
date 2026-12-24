//! Numbers and colors for drawing sprites and the backdrop, from `scene_look.ron`. Pure:
//! the embedded `data/scene_look.ron`, replaced whole by an `assets/scene_look.ron`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// Name of the override file inside the assets folder.
pub const FILE_NAME: &str = "scene_look.ron";

const DEFAULTS: &str = include_str!("../data/scene_look.ron");

/// Red, green and blue, 0 to 255.
pub type Rgb = [u8; 3];

/// The sky and layer colors behind one terrain preset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backdrop {
    pub top: Rgb,
    pub middle: Rgb,
    pub bottom: Rgb,
    pub far: Rgb,
    pub near: Rgb,
}

impl Backdrop {
    /// The sky's color `height` of the way down the view, `0..1`.
    pub fn sky(&self, height: f32) -> Rgb {
        let height = height.clamp(0.0, 1.0);
        if height < 0.5 {
            mix(self.top, self.middle, height * 2.0)
        } else {
            mix(self.middle, self.bottom, height * 2.0 - 1.0)
        }
    }
}

/// One tileable theme layer from `assets/backdrops/`, tinted with the far or near color.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeLayer {
    pub image: String,
    /// As a room layer's: 0 stays on the screen, 1 moves with the world.
    pub depth: f32,
    /// Also repeat upward, for layers that join themselves top to bottom.
    #[serde(default)]
    pub tile_up: bool,
}

/// A soft round light around something that glows.
#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub color: Rgb,
    /// World pixels.
    pub radius: f32,
    /// Opacity in the middle, 0 to 1.
    pub strength: f32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lights {
    enabled: bool,
    sources: BTreeMap<String, Source>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    color: String,
    radius: f32,
    strength: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneLook {
    pub warning_overlay: f32,
    pub death_fade_from: f32,
    pub layer_blend: f32,
    default_backdrop: Backdrop,
    backdrops: BTreeMap<String, Backdrop>,
    layers: BTreeMap<String, Vec<ThemeLayer>>,
    lights: BTreeMap<String, Light>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    warning_overlay: f32,
    death_fade_from: f32,
    layer_blend: f32,
    default_backdrop: String,
    backdrops: BTreeMap<String, Colors>,
    #[serde(default)]
    layers: BTreeMap<String, Vec<ThemeLayer>>,
    #[serde(default)]
    lights: Lights,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Colors {
    top: String,
    middle: String,
    bottom: String,
    far: String,
    near: String,
}

impl SceneLook {
    /// The embedded defaults, or `assets/scene_look.ron` when that file exists.
    pub fn load(assets: &Path) -> Result<Self, String> {
        match crate::assets::read_override(assets, FILE_NAME)? {
            Some(text) => Self::parse(&text)
                .map_err(|error| format!("{}: {error}", assets.join(FILE_NAME).display())),
            None => Ok(Self::default()),
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let file: File = ron::from_str(text).map_err(|error| error.to_string())?;
        for (name, value) in [
            ("warning_overlay", file.warning_overlay),
            ("death_fade_from", file.death_fade_from),
            ("layer_blend", file.layer_blend),
        ] {
            if !(0.0..=1.0).contains(&value) {
                return Err(format!("{name} must be between 0 and 1"));
            }
        }
        let mut backdrops = BTreeMap::new();
        for (name, colors) in &file.backdrops {
            let read = |text: &str| {
                parse_rgb(text).ok_or_else(|| format!("backdrop {name:?}: bad color {text:?}"))
            };
            let backdrop = Backdrop {
                top: read(&colors.top)?,
                middle: read(&colors.middle)?,
                bottom: read(&colors.bottom)?,
                far: read(&colors.far)?,
                near: read(&colors.near)?,
            };
            backdrops.insert(name.clone(), backdrop);
        }
        for (name, layers) in &file.layers {
            if layers.iter().any(|l| !(0.0..=1.0).contains(&l.depth)) {
                return Err(format!("layers {name:?}: depth must be between 0 and 1"));
            }
        }
        let mut lights = BTreeMap::new();
        for (name, source) in &file.lights.sources {
            let color = parse_rgb(&source.color)
                .ok_or_else(|| format!("light {name:?}: bad color {:?}", source.color))?;
            if !(0.0..=512.0).contains(&source.radius) || !(0.0..=1.0).contains(&source.strength) {
                return Err(format!(
                    "light {name:?}: radius must be 0 to 512 and strength 0 to 1"
                ));
            }
            if file.lights.enabled {
                let (radius, strength) = (source.radius, source.strength);
                lights.insert(
                    name.clone(),
                    Light {
                        color,
                        radius,
                        strength,
                    },
                );
            }
        }
        let default_backdrop = *backdrops
            .get(&file.default_backdrop)
            .ok_or_else(|| format!("no backdrop {:?}", file.default_backdrop))?;
        Ok(Self {
            warning_overlay: file.warning_overlay,
            death_fade_from: file.death_fade_from,
            layer_blend: file.layer_blend,
            default_backdrop,
            backdrops,
            layers: file.layers,
            lights,
        })
    }

    /// The colors behind a room that uses the terrain preset `preset`.
    pub fn backdrop(&self, preset: &str) -> &Backdrop {
        self.backdrops.get(preset).unwrap_or(&self.default_backdrop)
    }

    /// The light around `source`, or none when it has none or lights are switched off.
    pub fn light(&self, source: &str) -> Option<&Light> {
        self.lights.get(source)
    }

    /// The theme layers behind a room of `theme`, back to front; a theme without its own
    /// list has none.
    pub fn theme_layers(&self, theme: &str) -> &[ThemeLayer] {
        self.layers.get(theme).map_or(&[], Vec::as_slice)
    }

    /// Every theme layer of every theme.
    pub fn all_layers(&self) -> impl Iterator<Item = &ThemeLayer> {
        self.layers.values().flatten()
    }

    /// A background layer's color: its authored one moved toward the palette, far layers
    /// (depth near 0) toward `far` and near ones toward `near`. A see-through layer is light,
    /// glow or fog and keeps its own color.
    pub fn layer_color(
        &self,
        backdrop: &Backdrop,
        authored: (u8, u8, u8, u8),
        depth: f32,
    ) -> (u8, u8, u8, u8) {
        let (red, green, blue, alpha) = authored;
        if alpha < u8::MAX {
            return authored;
        }
        let target = mix(backdrop.far, backdrop.near, depth.clamp(0.0, 1.0));
        let [red, green, blue] = mix([red, green, blue], target, self.layer_blend);
        (red, green, blue, alpha)
    }

    /// Opacity of a sprite `progress` (0 to 1) of the way through dying.
    pub fn death_alpha(&self, progress: f32) -> f32 {
        let from = self.death_fade_from;
        if progress <= from || from >= 1.0 {
            return if progress >= 1.0 { 0.0 } else { 1.0 };
        }
        (1.0 - (progress - from) / (1.0 - from)).clamp(0.0, 1.0)
    }
}

impl Default for SceneLook {
    fn default() -> Self {
        Self::parse(DEFAULTS).expect("valid embedded scene look")
    }
}

fn mix(from: Rgb, to: Rgb, amount: f32) -> Rgb {
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round();
    [
        channel(from[0], to[0]) as u8,
        channel(from[1], to[1]) as u8,
        channel(from[2], to[2]) as u8,
    ]
}

fn parse_rgb(text: &str) -> Option<Rgb> {
    if !text.is_ascii() || text.len() != 6 {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

#[cfg(test)]
mod tests;
