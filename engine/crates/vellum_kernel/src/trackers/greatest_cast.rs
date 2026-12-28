//! The greatest mana value among the spells of a kind that each player cast this turn
//! ([`Tally::GreatestCastManaValue`]): "the greatest mana value among instant and sorcery spells
//! you've cast this turn".
//!
//! Each kind some card of the game asks for has a place among the counts of the turn, which ends
//! with it as the others do. A game that asks for none has no place and compares nothing.
//!
//! Implements: none. Stores what casting a spell notes.

#[cfg(doc)]
use vellum_card::Tally;
use vellum_card::{Filter, Words};

use super::Tallies;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;
use crate::table::GameTable;

/// How many different filters the cards of a game may name with [`Tally::GreatestCastManaValue`],
/// each with a place.
pub const GREATEST_CAST_PLACES: usize = 4;

impl Tallies {
    /// Gives each of `filters` the lowest place that no count has.
    pub(super) fn place_greatest_casts(&mut self, filters: Vec<&'static Filter>) {
        for filter in filters {
            let free = self
                .free()
                .expect("a place for each filter whose greatest mana value is kept");
            self.greatest_casts.push((filter, free));
        }
    }
}

impl<L: Layout> State<L> {
    /// Notes the mana value of the spell in `slot`, which `player` just cast, for each filter that
    /// accepts it. In a game whose cards name none it writes nothing, at the cost of one load of
    /// the table. [`Full`] when the layout has no room for the value.
    #[inline]
    pub fn note_greatest_cast(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        if t.tallies().greatest_casts.is_empty() {
            return Ok(());
        }
        self.raise_greatest_casts(t, player, slot)
    }

    #[cold]
    #[inline(never)]
    fn raise_greatest_casts(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let value = L::Count::try_from_u64(self.mana_value(t, slot)).ok_or(Full::here())?;
        for &(filter, place) in &t.tallies().greatest_casts {
            if filter.matches(self, t, slot, player, &Words::NONE) {
                let row = self.trackers.counts[player.index()].as_mut();
                let greatest = row.get_mut(usize::from(place)).ok_or(Full::here())?;
                *greatest = (*greatest).max(value);
            }
        }
        self.tally_changed(t);
        Ok(())
    }

    /// The greatest mana value among the spells `filter` accepts that `player` cast this turn, each
    /// as it became cast ([`State::note_greatest_cast`]), and zero with none.
    pub fn greatest_cast(&self, t: &GameTable, filter: &Filter, player: Seat) -> L::Count {
        (t.tallies().greatest_casts.iter())
            .find(|(named, _)| *named == filter)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }
}
