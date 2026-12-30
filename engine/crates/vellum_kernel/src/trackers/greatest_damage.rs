//! The greatest damage that one source dealt one permanent or player at one time this turn
//! ([`vellum_card::Amount::GreatestDamageThisTurn`]).
//!
//! Implements: none. Stores what dealing damage notes.

use vellum_card::Span;

use super::Count;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Notes that one source dealt one permanent or player `amount` damage, if no other did more
    /// this turn. The row of the player whose turn it is holds the number, since it belongs to no
    /// player, and the turn ends it as it ends the other counts. [`Full`] when the layout has no
    /// room for it. Out of line: only a game with a card that asks comes here
    /// ([`crate::Capability::GreatestDamage`]).
    #[cold]
    #[inline(never)]
    pub fn note_greatest_damage(&mut self, t: &GameTable, amount: L::Count) -> Result<(), Full> {
        if let Some(place) = t.tally_place(Count::GreatestDamage, Span::ThisTurn) {
            let row = self.trackers.counts[self.turn.active.index()].as_mut();
            let greatest = row.get_mut(usize::from(place)).ok_or(Full::here())?;
            if *greatest < amount {
                *greatest = amount;
                self.tally_changed(t);
            }
        }
        Ok(())
    }

    /// The greatest damage noted this turn ([`State::note_greatest_damage`]), zero with none.
    pub fn greatest_damage(&self, t: &GameTable) -> L::Count {
        (self.seated().in_seat_order())
            .map(|player| self.counted(t, Count::GreatestDamage, Span::ThisTurn, player))
            .max()
            .unwrap_or(L::Count::ZERO)
    }
}
