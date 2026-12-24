//! The dungeon cards a game can bring in as its players venture: the definitions of its
//! table whose type is dungeon, numbered from 1 in the table's order. A player's place in a
//! dungeon (`crate::player_marks::DungeonPlace`) names its dungeon by that number.
//!
//! Implements: none. Indexes the game's dungeon definitions for the rules of venturing.

use vellum_card::{CardDef, Subtype, Types, Words};

use super::GameTable;
use crate::ids::CardId;

/// Whether `def` is a dungeon card (see CR 309.1), by its first face's card type.
pub(super) fn is_dungeon(def: &CardDef) -> bool {
    def.faces
        .first()
        .is_some_and(|face| face.types.contains(Types::DUNGEON))
}

/// The indices in `defs` of its dungeons, in order: number `n` is the one at `n - 1`.
pub(super) fn numbered(defs: &[&'static CardDef]) -> Vec<usize> {
    (0..defs.len())
        .filter(|&index| is_dungeon(defs[index]))
        .collect()
}

impl GameTable {
    /// The game's dungeons with their numbers, from 1 to at most 7.
    fn numbered_dungeons(&self) -> impl Iterator<Item = (&'static CardDef, u8)> + '_ {
        self.dungeons
            .iter()
            .map(|&index| self.defs[index])
            .zip(1..=7)
    }

    /// Dungeons eligible for a generic venture. Undercity requires venturing into Undercity.
    pub fn venture_dungeons(&self) -> impl Iterator<Item = u8> + '_ {
        self.numbered_dungeons().filter_map(|(def, number)| {
            (!def.faces[0]
                .subtypes
                .read(&Words::NONE)
                .contains(Subtype::Undercity))
            .then_some(number)
        })
    }

    /// The table number of the dungeon with the given printed name.
    #[cold]
    pub fn dungeon_named(&self, name: &str) -> Option<u8> {
        self.numbered_dungeons()
            .find_map(|(def, number)| (def.name == name).then_some(number))
    }

    /// The game index of dungeon number `number` (from 1), and its definition, if the game
    /// has it. While a player is in a dungeon, every check for state-based actions reads it.
    #[cold]
    pub fn dungeon<C: CardId>(&self, number: u8) -> Option<(C, &'static CardDef)> {
        let nth = usize::from(number.checked_sub(1)?);
        let &index = self.dungeons.get(nth)?;
        Some((C::from_index(index), self.defs[index]))
    }

    /// The number (from 1) of the game's first dungeon with the subtype `quality`, which
    /// "venture into [quality]" brings in (see CR 701.49d), if it has one: Undercity's, for
    /// the initiative.
    #[cold]
    pub fn dungeon_of(&self, quality: Subtype) -> Option<u8> {
        self.numbered_dungeons().find_map(|(def, number)| {
            def.faces[0]
                .subtypes
                .read(&Words::NONE)
                .contains(quality)
                .then_some(number)
        })
    }
}
