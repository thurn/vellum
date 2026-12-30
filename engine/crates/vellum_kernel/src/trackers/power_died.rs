//! The total power of the creatures of a kind that died under each player's control this turn
//! ([`Tally::PowerDied`]): "the total power of Daleks that died this turn".
//!
//! Each kind some card of the game asks for has two places among the counts of the turn, which end
//! with it as the others do. A game that asks for none has no place.
//!
//! Implements: none. Stores what a zone change notes.

use vellum_card::Filter;
#[cfg(doc)]
use vellum_card::Tally;

use super::places::Tallies;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;
use crate::table::GameTable;

/// How many different filters the cards of a game may name with [`Tally::PowerDied`], each with two
/// places.
pub const POWER_DIED_FILTERS: usize = 2;

/// Where the game keeps the power of the creatures a filter accepts that died. A count is never
/// below zero and a power can be (see CR 107.1b), so powers above zero and powers below zero are
/// added up apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerPlaces {
    /// Which creatures.
    pub filter: &'static Filter,
    /// The place of the sum of the powers above zero.
    pub above: u8,
    /// The place of the sum of how far the others were below zero.
    pub below: u8,
}

impl Tallies {
    /// Gives each of `filters` two places that no count has.
    pub(super) fn place_power_died(&mut self, filters: Vec<&'static Filter>) {
        for filter in filters {
            let above = self
                .free()
                .expect("a place for each filter whose power is added up");
            // Taken before the next search, which so finds another.
            self.power_died.push(PowerPlaces {
                filter,
                above,
                below: above,
            });
            let below = self
                .free()
                .expect("a place for each filter whose power is added up");
            let last = self.power_died.last_mut().expect("just added");
            last.below = below;
        }
    }

    /// Each filter whose creatures' power is added up as they die ([`Tally::PowerDied`]), with the
    /// places of the sums ([`State::count_at`]).
    #[inline]
    pub fn power_died(&self) -> &[PowerPlaces] {
        &self.power_died
    }
}

impl<L: Layout> State<L> {
    /// The total power of the creatures `filter` accepts that died under `player`'s control this
    /// turn, each with the power it had just before. It is below zero when those below zero
    /// outweigh the rest.
    pub fn power_died(&self, t: &GameTable, filter: &Filter, player: Seat) -> i64 {
        let Some(places) = (t.tallies().power_died().iter()).find(|kept| kept.filter == filter)
        else {
            return 0;
        };
        let row = self.trackers.counts[player.index()].as_ref();
        let at = |place: u8| (row.get(usize::from(place))).map_or(0, |n| n.to_i64());
        at(places.above).saturating_sub(at(places.below))
    }
}
