//! Crumbling and moving platforms in play (`crate::crumble`, `crate::moving`,
//! `docs/puzzles.md`): the player's tick among the pieces, and a fresh start whenever a room is
//! entered. Nothing about them is remembered by the run.
use super::GameState;
use crate::player::PlayerInput;

impl GameState {
    /// Moves the player for one tick among the terrain and the pieces still standing (walls,
    /// barriers, platforms): `RoomPuzzles::step_player`.
    pub(super) fn move_player(&mut self, input: PlayerInput, delta_seconds: f32) {
        let room = &mut self.rooms[self.current];
        let bounds = room.world_bounds();
        room.puzzles.step_player(
            &mut self.player,
            input,
            delta_seconds,
            bounds,
            &room.terrain,
        );
    }

    /// The player has just been put into the room being played: its crumbling platforms start
    /// whole and its moving platforms at the start of their paths.
    pub(super) fn reset_crumbles(&mut self) {
        self.rooms[self.current].puzzles.reset_crumbles();
        self.rooms[self.current].puzzles.reset_movers();
    }
}

#[cfg(test)]
mod editor_tests;
#[cfg(test)]
mod mover_tests;
#[cfg(test)]
mod tests;
