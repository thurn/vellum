//! How many cards were in each player's starting deck.
//!
//! In most games the table's deck lists say it. A restarted game begins with other decks: it is a
//! new game (see CR 728.1), whose decks hold every card that was in the game it replaces but those
//! the restarting effect exempts (see CR 728.2, see CR 728.5). So does a subgame, whose decks are
//! the libraries of the main game (see CR 730.2). Those two record the numbers with the game's
//! seating, only in a game with a card that asks ([`Capability::ReadsStartingDeck`]).
//!
//! Implements: none. Counts the decks that [`State::restart`] and [`State::deal_subgame`] deal.

use super::Seating as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// How many cards were in `player`'s starting deck, their commander included. A card that
    /// has changed owner or left the game since still counts.
    pub fn starting_deck_len(&self, t: &GameTable, player: Seat) -> usize {
        self.seating.starting_decks().map_or_else(
            || t.starting_deck_len(player),
            |cards| usize::from(cards[player.index()]),
        )
    }

    /// Records how many cards each player begins this game with, which a restart or a subgame has
    /// just dealt: those of their library and their commanders in the command zone. Nothing, in a
    /// game no card of which asks.
    ///
    /// # Errors
    ///
    /// [`Full`] in [`crate::Small`], which has no room for the numbers.
    #[cold]
    #[inline(never)]
    pub fn record_starting_decks(&mut self, t: &GameTable) -> Result<(), Full> {
        if !t.can(Capability::ReadsStartingDeck) {
            return Ok(());
        }
        let mut decks = [0; Seat::MAX];
        for player in self.seated().in_seat_order() {
            let commanders = self
                .commanders_of(player)
                .filter(|slot| self.object(slot).zone() == Zone::Command);
            let cards = self.library(player).len()
                + usize::try_from(commanders.count()).expect("a count of commanders");
            decks[player.index()] = u16::try_from(cards).expect("a deck's size fits in u16");
        }
        self.seating.record_starting_decks(decks)
    }
}
