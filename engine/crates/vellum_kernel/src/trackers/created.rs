//! How many tokens of a kind each player created this turn
//! ([`Tally::CreatedMatching`]): "the number of Treasure tokens you created this turn".
//!
//! Each kind some card of the game asks for has a place among the counts of the turn, which ends
//! with it as the others do. A game that asks for none has no place and judges no token.
//!
//! Implements: none. Stores what creating tokens notes.

use vellum_card::Filter;
#[cfg(doc)]
use vellum_card::Tally;

use super::Tallies;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;
use crate::table::GameTable;

/// How many different filters the cards of a game may name with [`Tally::CreatedMatching`], each
/// with a place for its count.
pub const CREATED_FILTER_PLACES: usize = 4;

impl Tallies {
    /// Gives each of `filters` the lowest place that no count has.
    pub(super) fn place_created(&mut self, filters: Vec<&'static Filter>) {
        for filter in filters {
            let free = self
                .free()
                .expect("a place for each filter that counts the tokens created");
            self.created.push((filter, free));
        }
    }

    /// Each filter whose tokens a card counts as they are created ([`Tally::CreatedMatching`]),
    /// with the place of their count ([`State::count_at`]).
    #[inline]
    pub fn created(&self) -> &[(&'static Filter, u8)] {
        &self.created
    }
}

impl<L: Layout> State<L> {
    /// How many tokens that `filter` accepts `player` created this turn, each judged as it was
    /// created ([`State::count_at`]).
    pub fn created_matching(&self, t: &GameTable, filter: &Filter, player: Seat) -> L::Count {
        (t.tallies().created.iter())
            .find(|(counted, _)| *counted == filter)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }
}
