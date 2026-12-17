//! How `GameState` owns the title screen (`crate::title_menu`): whether it is open, what its
//! buttons do and how the pause menu's Exit gets back to it. While it is open the world stands
//! still (`is_paused`). A new `GameState` starts in play; `main.rs` calls `open_title`.

use super::GameState;
use crate::title_menu::{TitleItem, TitleMenu};

/// What the front end must do after a press on the title screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleOutcome {
    Continue,
    /// The program should end.
    Quit,
}

impl GameState {
    /// True while the title screen is up, its Settings screen included.
    pub fn title_open(&self) -> bool {
        self.title_open
    }

    /// The title screen's menu, for drawing.
    pub fn title_menu(&self) -> &TitleMenu {
        &self.title_menu
    }

    /// Shows the title screen with Play selected, closing whatever was open over the world.
    pub fn open_title(&mut self) {
        self.pause_menu.close();
        self.shop.close();
        self.map.open = false;
        self.inventory_open = false;
        self.title_menu = TitleMenu::default();
        self.title_open = true;
    }

    /// The title's buttons answer only while they are showing.
    fn title_buttons_showing(&self) -> bool {
        self.title_open && !self.pause_menu.is_open()
    }

    /// Moves the selection by `steps` buttons (negative is up).
    pub fn title_step(&mut self, steps: i32) {
        if self.title_buttons_showing() {
            self.title_menu.step(steps);
        }
    }

    /// The mouse is resting on `item`.
    pub fn title_hover(&mut self, item: TitleItem) {
        if self.title_buttons_showing() {
            self.title_menu.select(item);
        }
    }

    /// Presses the selected button (Enter).
    pub fn title_activate_selected(&mut self) -> TitleOutcome {
        self.title_activate(self.title_menu.selected_item())
    }

    /// Presses `item` (a mouse click). Play returns to the world as it was left (the hub, after
    /// Exit); Settings opens the Settings screen over the title.
    pub fn title_activate(&mut self, item: TitleItem) -> TitleOutcome {
        if !self.title_buttons_showing() {
            return TitleOutcome::Continue;
        }
        self.title_menu.select(item);
        match item {
            TitleItem::Play => self.title_open = false,
            TitleItem::Settings => self.pause_menu.open_settings_only(),
            TitleItem::Quit => return TitleOutcome::Quit,
        }
        TitleOutcome::Continue
    }

    /// The pause menu's Exit. A run in progress is given up (its coins banked as abandoned) and
    /// the title screen opens with the game back in the hub behind it. In a test room Exit goes
    /// back to the editor instead, as F2 does, so the unsaved draft is not left behind.
    ///
    /// The error is why the abandoned run's coins were not saved, or why the hub could not be
    /// rebuilt; the title opens all the same.
    pub fn exit_to_title(&mut self) -> Result<(), String> {
        if self.testing_room() {
            self.pause_menu.close();
            return self.end_test_room();
        }
        let was_running = self.run_in_progress();
        self.abandon_run();
        let mut problem = self
            .run_message()
            .filter(|_| was_running)
            .map(str::to_owned);
        self.continue_after_result();
        if self.showing_result() {
            problem = self.run_message().map(str::to_owned);
        }
        self.open_title();
        problem.map_or(Ok(()), Err)
    }
}
