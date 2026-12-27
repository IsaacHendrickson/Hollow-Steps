//! How `GameState` sets itself up for a screenshot (`crate::shot`): `stage_world` picks the room
//! before the world runs, `stage_screen` opens the screen afterwards, both through the same
//! rules play uses. For a game that was never given a config file, so nothing is saved.

use super::GameState;
use crate::item::Item;
use crate::pause_menu::{PauseItem, PauseScreen};
use crate::profile::Profile;
use crate::room::RoomId;
use crate::room_preview::load::parse_id;
use crate::shot::{Shot, Subject, SEED};

/// Coins shown as carried, and as banked in the shop: enough to buy some upgrades and not others.
const CARRIED_COINS: u32 = 37;
const BANKED_COINS: u32 = 250;

impl GameState {
    /// Before the world runs: the fixed seed, the tier, the room (or the title) and the player's
    /// place in it.
    pub fn stage_world(&mut self, shot: &Shot) -> Result<(), String> {
        self.set_fixed_seed(Some(SEED));
        if shot.subject == Subject::Title {
            self.open_title();
            return Ok(());
        }
        let hub = self.run_config().hub_room;
        let start = self.run_config().start_room;
        let room = match &shot.subject {
            Subject::Room(name) => parse_id(&self.assets, name)?,
            Subject::Shop => hub.ok_or("run.ron names no hub, so there is no shop")?,
            _ => start,
        };
        if shot.tier > 0 {
            self.set_profile(Profile {
                tier: shot.tier,
                ..Profile::default()
            })?;
        }
        self.stage_room(room)?;
        if let Some(at) = shot.at {
            self.stage_player(at);
        } else if shot.subject == Subject::Shop {
            let shop = self.shop_position().ok_or("run.ron places no shop")?;
            self.stage_player(shop);
        }
        Ok(())
    }

    /// Builds the rooms as a run with the fixed seed would (no flips, the authored dungeon) and
    /// stands the player at `id`'s spawn. Anywhere but the hub counts as being on a run.
    fn stage_room(&mut self, id: RoomId) -> Result<(), String> {
        let in_hub = self.run_config().hub_room == Some(id);
        if !in_hub {
            self.stage_rooms_for_run(SEED)?;
        }
        let index = self
            .room_index(id)
            .ok_or_else(|| format!("there is no room {id:?}"))?;
        let spawn = self.rooms[index].spawn;
        self.enter_room(index, spawn);
        self.stage_phase(in_hub);
        Ok(())
    }

    /// Puts the player's centre at `at`, kept inside the room.
    pub fn stage_player(&mut self, at: macroquad::math::Vec2) {
        let bounds = self.world_bounds();
        self.player.place_at(at, bounds);
    }

    /// After the world has run: opens the screen the shot is of.
    pub fn stage_screen(&mut self, shot: &Shot) -> Result<(), String> {
        let open = match shot.subject {
            Subject::Title => self.title_open(),
            Subject::Room(_) => true,
            Subject::Pause => {
                self.press_escape();
                self.pause_menu().is_open()
            }
            Subject::Settings => {
                self.press_escape();
                self.pause_activate(PauseItem::Settings);
                self.pause_menu().screen() == Some(PauseScreen::Settings)
            }
            Subject::Confirm => {
                self.press_escape();
                self.pause_activate(PauseItem::AbandonRun);
                self.pause_menu().screen() == Some(PauseScreen::Confirm)
            }
            Subject::Shop => {
                self.set_profile(Profile {
                    coins: BANKED_COINS,
                    ..Profile::default()
                })?;
                self.open_shop()
            }
            Subject::Inventory => {
                self.coin_count = CARRIED_COINS;
                for item in [Item::AmberShard, Item::Dash, Item::Key(1)] {
                    self.player.collect_item(item);
                }
                self.toggle_inventory();
                self.inventory_open()
            }
            Subject::Charms => {
                self.stage_charms();
                self.toggle_inventory();
                self.inventory_open()
            }
            Subject::Map => {
                // The authored dungeon's first two rooms, so the map has something to show.
                for id in [RoomId::Second, RoomId::First] {
                    self.map.discovery.record(id);
                }
                self.toggle_map();
                self.map_open()
            }
            Subject::Result => {
                self.coin_count = CARRIED_COINS;
                self.abandon_run();
                self.run_result().is_some()
            }
        };
        if open {
            Ok(())
        } else {
            Err(format!("the {:?} screen did not open", shot.subject))
        }
    }

    /// Every charm owned and as many worn as the mana allows, up to two.
    fn stage_charms(&mut self) {
        let ids: Vec<String> = self
            .charms
            .charms()
            .iter()
            .map(|charm| charm.id.clone())
            .collect();
        for id in &ids {
            self.charm_state.grant(id);
        }
        for id in &ids {
            if self.charm_state.equipped().len() < 2 {
                self.toggle_charm(id);
            }
        }
        self.charm_menu.clear_message();
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::shot::parse;

    fn shipped() -> GameState {
        GameState::try_new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap()
    }

    fn shot(what: &str) -> Shot {
        let args = ["--shot", what, "out.png"].map(str::to_owned);
        parse(&args).unwrap().unwrap()
    }

    fn staged(what: &str) -> GameState {
        let mut game = shipped();
        let shot = shot(what);
        game.stage_world(&shot).unwrap();
        for _ in 0..crate::shot::SETTLE_TICKS {
            game.update(Default::default(), 1.0 / 120.0);
        }
        game.stage_screen(&shot).unwrap();
        game
    }

    // These read the shipped assets only to check that each screen opens; no names, numbers or
    // layouts are asserted.
    #[test]
    fn every_screen_can_be_staged() {
        assert!(staged("title").title_open());
        assert!(staged("pause").pause_menu().is_open());
        assert!(staged("settings").pause_menu().is_open());
        assert!(staged("confirm").pause_menu().is_open());
        assert!(staged("shop").shop_open());
        assert!(staged("inventory").inventory_open());
        assert!(staged("charms").inventory_open());
        assert!(staged("map").map_open());
        assert!(staged("result").run_result().is_some());
    }

    #[test]
    fn a_staged_room_is_still_the_room_after_the_world_runs() {
        let game = staged("second");
        assert_eq!(game.room().id, RoomId::Second);
        assert!(game.run_in_progress());
    }

    #[test]
    fn a_room_that_does_not_exist_is_refused() {
        let mut game = shipped();
        assert!(game.stage_world(&shot("room_99999")).is_err());
        assert!(game.stage_world(&shot("kitchen")).is_err());
    }
}
