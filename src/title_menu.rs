//! The title screen's menu: Play, Settings, Quit.
//!
//! Pure state and layout, no window, in the pause menu's pattern. `GameState` owns one and
//! holds the world still while the title is open (`game::title_link`); `title_screen` turns
//! keys and the mouse into the calls below and draws the result. Settings is the pause menu's
//! own Settings screen, opened on its own (`PauseMenu::open_settings_only`).

use macroquad::math::{Rect, Vec2};

use crate::camera::{anchored, Anchor};

/// The name shown above the buttons.
pub const TITLE: &str = "Hollow Steps";

const BUTTON_SIZE: Vec2 = Vec2::new(280.0, 48.0);
const BUTTON_GAP: f32 = 16.0;
/// How far the buttons sit below the middle of the screen, leaving the title room above.
const BUTTONS_DROP: f32 = 40.0;
/// The space between the title and the first button.
const TITLE_GAP: f32 = 44.0;

/// A button of the title screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleItem {
    #[default]
    Play,
    Settings,
    Quit,
}

impl TitleItem {
    /// The buttons, top to bottom.
    pub const ALL: [TitleItem; 3] = [TitleItem::Play, TitleItem::Settings, TitleItem::Quit];

    pub fn label(self) -> &'static str {
        match self {
            Self::Play => "Play",
            Self::Settings => "Settings",
            Self::Quit => "Quit",
        }
    }
}

/// Which button of the title screen is selected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TitleMenu {
    selected: TitleItem,
}

impl TitleMenu {
    pub fn selected_item(&self) -> TitleItem {
        self.selected
    }

    /// Moves the selection by `steps` buttons (negative is up), wrapping around the ends.
    pub fn step(&mut self, steps: i32) {
        let count = TitleItem::ALL.len() as i32;
        let index = TitleItem::ALL
            .iter()
            .position(|&item| item == self.selected)
            .unwrap_or(0) as i32;
        self.selected = TitleItem::ALL[(index + steps.rem_euclid(count)) as usize % count as usize];
    }

    /// Selects `item` (the mouse resting on it).
    pub fn select(&mut self, item: TitleItem) {
        self.selected = item;
    }
}

/// The buttons with their rectangles on a `view`-sized screen, top to bottom, centered.
pub fn button_rects(view: Vec2) -> [(TitleItem, Rect); 3] {
    let count = TitleItem::ALL.len() as f32;
    let block = Vec2::new(
        BUTTON_SIZE.x,
        count * BUTTON_SIZE.y + (count - 1.0) * BUTTON_GAP,
    );
    let top_left = anchored(view, Anchor::Center, block, Vec2::new(0.0, BUTTONS_DROP));
    let mut row = 0.0;
    TitleItem::ALL.map(|item| {
        let y = top_left.y + row * (BUTTON_SIZE.y + BUTTON_GAP);
        row += 1.0;
        (item, Rect::new(top_left.x, y, BUTTON_SIZE.x, BUTTON_SIZE.y))
    })
}

/// The top-left corner of a title `size` big: centered, a little above the first button.
pub fn title_origin(view: Vec2, size: Vec2) -> Vec2 {
    let x = anchored(view, Anchor::TopCenter, size, Vec2::ZERO).x;
    let first = button_rects(view)[0].1;
    Vec2::new(x, first.y - TITLE_GAP - size.y)
}

/// The button under `point` (virtual-screen coordinates), if any.
pub fn item_at(view: Vec2, point: Vec2) -> Option<TitleItem> {
    button_rects(view)
        .into_iter()
        .find(|(_, rect)| rect.contains(point))
        .map(|(item, _)| item)
}

#[cfg(test)]
mod tests;
