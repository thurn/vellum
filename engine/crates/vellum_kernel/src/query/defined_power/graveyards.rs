//! How many graveyards hold some number of cards ([`CountedGraveyards`]).
//!
//! Implements: none. A count of cards in a graveyard has no rule of its own.

use vellum_card::Words;

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::static_ability::{CountedGraveyards, GraveyardScope};
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// "Each graveyard with seven or more cards in it", for `you`, the controller of the ability
    /// that asks. A graveyard that every player shares is one graveyard. Which cards count is as
    /// [`State::graveyard_cards_passing`] says.
    #[cold]
    #[inline(never)]
    pub fn graveyards_counted(
        &self,
        t: &GameTable,
        counted: CountedGraveyards,
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        let CountedGraveyards {
            scope,
            filter,
            comparison,
            size,
        } = counted;
        (self.graveyard_owners(scope, you).in_seat_order())
            .filter(|&owner| {
                let of_owner = GraveyardScope::Controller;
                let cards = self.graveyard_cards_passing(t, of_owner, Some(owner), filter, words);
                let cards = i64::try_from(cards).unwrap_or(i64::MAX);
                comparison.holds_wide(cards, i64::from(size))
            })
            .count()
    }
}
