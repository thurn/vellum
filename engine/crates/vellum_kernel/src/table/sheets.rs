//! The sticker sheets that each player registered for the game.
//!
//! Implements: none. Keeps what the host submitted, for the rules that choose among them.

use vellum_card::SheetId;

use super::{Capability, GameTable};
use crate::ids::Seat;

impl GameTable {
    /// Has `player` bring `sheets` to the game, in the order submitted, which whoever built the
    /// table has checked: at least ten different ones, or up to three of a limited pool (see
    /// CR 123.2a and see CR 123.2b). A sheet listed twice is two sheets.
    pub fn register_sheets(&mut self, player: Seat, sheets: &[SheetId]) {
        self.sheets[player.index()] = sheets.to_vec();
        // Every sheet has name stickers, whose words the queries of names must read.
        if !sheets.is_empty() {
            self.capabilities |= Capability::SetsNames.bit();
        }
    }

    /// The sheets `player` brought, of which the rules choose three as the game begins if there are
    /// more.
    pub fn registered_sheets(&self, player: Seat) -> &[SheetId] {
        &self.sheets[player.index()]
    }

    /// Whether any player brought sticker sheets.
    pub fn has_sheets(&self) -> bool {
        self.sheets.iter().any(|sheets| !sheets.is_empty())
    }
}
