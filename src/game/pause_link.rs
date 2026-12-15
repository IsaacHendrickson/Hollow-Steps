//! How `GameState` owns the pause menu: the Escape key, the paused check the loop and
//! `update` share, and the accessors `main.rs` drives the menu through.

use super::GameState;
use crate::keybinds::{Action, Slot};
use crate::pause_menu::{seed_label, PauseItem, PauseMenu, PauseOutcome};

impl GameState {
    /// The pause menu, for drawing.
    pub fn pause_menu(&self) -> &PauseMenu {
        &self.pause_menu
    }

    /// The pause menu's seed line ("Seed <hex>") while a run is going; `None` in the hub, in a
    /// test room and in a game with no hub.
    pub fn pause_seed_label(&self) -> Option<String> {
        seed_label(self.run_in_progress(), self.run_seed())
    }

    /// True while the world stands still for the title screen, the inventory, the map, the
    /// hub's shop, the pause menu or a run's result screen. The editor stops the world too, but it is not "paused": it has its
    /// own loop.
    pub fn is_paused(&self) -> bool {
        self.title_open
            || self.inventory_open
            || self.map.open
            || self.shop.is_open()
            || self.pause_menu.is_open()
            || self.showing_result()
    }

    /// The Escape key during play. It closes the shop, the map or the inventory if one is open;
    /// otherwise it opens the pause menu, closes it, or goes back from Settings. Ignored while
    /// the editor is open (the editor has no pause menu) and on the result screen (only Enter
    /// leaves it). On the title it only backs out of the Settings screen.
    pub fn press_escape(&mut self) {
        if self.title_open {
            if self.pause_menu.is_open() {
                self.pause_menu.escape();
                self.save_left_settings();
            }
            return;
        }
        if self.editor.is_some() || self.showing_result() {
            return;
        }
        if self.shop.is_open() {
            self.shop.close();
        } else if self.map.open {
            self.map.open = false;
        } else if self.inventory_open {
            self.inventory_open = false;
        } else {
            // A run in progress adds Abandon run to the main screen.
            self.pause_menu.set_in_run(self.run_in_progress());
            self.pause_menu.escape();
            self.save_left_settings();
        }
    }

    /// Moves the menu selection by `steps` buttons (negative is up). Does nothing while the
    /// menu is closed.
    pub fn pause_step(&mut self, steps: i32) {
        self.pause_menu.step(steps);
    }

    /// The mouse is resting on `item`.
    pub fn pause_hover(&mut self, item: PauseItem) {
        self.pause_menu.select(item);
    }

    /// Left (negative) or Right: moves the selected slider, or the highlight to the other key
    /// of the selected keybind row.
    pub fn pause_step_slot(&mut self, steps: i32) {
        match self.pause_menu.selected_item().and_then(PauseItem::slider) {
            Some(slider) => self.step_setting(slider, steps),
            None => self.pause_menu.step_slot(steps),
        }
    }

    /// The mouse is resting on one key button of a keybind row.
    pub fn pause_hover_slot(&mut self, action: Action, slot: Slot) {
        self.pause_menu.select_slot(action, slot);
    }

    /// Presses the selected button (Enter). Reset keybinds is done here; only `Exit` is left
    /// for the front end.
    pub fn pause_activate_selected(&mut self) -> PauseOutcome {
        let outcome = self.pause_menu.activate_selected();
        self.finish_pause_press(outcome)
    }

    /// Presses `item` (a mouse click).
    pub fn pause_activate(&mut self, item: PauseItem) -> PauseOutcome {
        let outcome = self.pause_menu.activate(item);
        self.finish_pause_press(outcome)
    }

    /// Presses one key button of a keybind row (a mouse click): the menu waits for a new key.
    pub fn pause_activate_slot(&mut self, action: Action, slot: Slot) -> PauseOutcome {
        self.pause_menu.activate_slot(action, slot)
    }
}
