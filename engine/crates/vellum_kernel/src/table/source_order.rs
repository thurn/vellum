//! The order in which a player's alike mana sources are spent, when nothing else tells them
//! apart: by their places in that player's own list, with the cards that are spells on one face
//! and lands on another after the rest.
//!
//! Implements: CR 605.3a
//!
//! CR 605.3a: "A player may activate an activated mana ability whenever they have priority,
//! whenever they are casting a spell or activating an ability that requires a mana payment, or
//! whenever a rule or effect asks for a mana payment, even if it's in the middle of casting or
//! resolving a spell or activating or resolving an ability."
//!
//! The rules leave the choice to the player, and a payment plan makes it for them. A game index
//! depends on which seat's list named a card first, so it cannot make the choice: the same
//! board would be paid for differently with the seats swapped. A card's place in the paying
//! player's list moves with the player, and keeps the order the list was written in. A modal
//! double-faced card's land goes last, because a player who can return it to hand would rather
//! have it untapped than one of the lands that are only lands.

use vellum_card::{CardDef, Types};

use super::GameTable;
use crate::ids::Seat;

/// For each seat, the place of each game index in that seat's order.
#[derive(Clone, Debug, Default)]
pub(super) struct SourceOrder(Vec<Vec<usize>>);

impl SourceOrder {
    /// The orders of the seats of `decks`. A seat with no list of its own, as in the
    /// shared-deck format, reads the first seat's. Cards outside the list, such as tokens,
    /// come after it by name.
    pub(super) fn new(defs: &[&'static CardDef], decks: &[Vec<usize>]) -> Self {
        let mut by_name: Vec<usize> = (0..defs.len()).collect();
        by_name.sort_by_key(|&index| defs[index].name);
        let order = |deck: &Vec<usize>| {
            let deck = if deck.is_empty() { &decks[0] } else { deck };
            let mut places = vec![usize::MAX; defs.len()];
            for (place, &index) in deck.iter().enumerate() {
                places[index] = places[index].min(place);
            }
            for (rank, &index) in by_name.iter().enumerate() {
                if places[index] == usize::MAX {
                    places[index] = deck.len() + rank;
                }
            }
            for (index, def) in defs.iter().enumerate() {
                let front_is_land = def.front().types.contains(Types::LAND);
                if !front_is_land && def.faces.iter().any(|f| f.types.contains(Types::LAND)) {
                    places[index] += deck.len() + defs.len();
                }
            }
            places
        };
        Self(decks.iter().map(order).collect())
    }
}

impl GameTable {
    /// Where the card at game index `index` comes in the order `player`'s sources are spent.
    #[inline]
    #[must_use]
    pub fn source_order(&self, player: Seat, index: usize) -> usize {
        self.source_order.0[player.index()][index]
    }
}
