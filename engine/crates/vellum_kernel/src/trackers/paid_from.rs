//! Per-turn counts of spells cast using mana produced by a permanent of a given subtype
//! ([`vellum_card::Tally::SpellsPaidFrom`]).
//!
//! Implements: none. Allocates and reads the per-player count places for subtype-paid spells.

use vellum_card::Subtype;

use super::places::Tallies;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;
use crate::table::GameTable;

/// How many different subtypes the cards of a game may count spells paid with mana from
/// ([`vellum_card::Tally::SpellsPaidFrom`]), each with a place for its count.
pub const PAID_FROM_PLACES: usize = 4;

impl Tallies {
    /// Gives each subtype in `subtypes` a place of its own in this table.
    pub(super) fn place_paid_from(&mut self, subtypes: Vec<Subtype>) {
        for subtype in subtypes {
            let free = self
                .free()
                .expect("a place for each subtype whose paid spells are counted");
            self.paid_from.push((subtype, free));
        }
    }

    /// Each subtype whose paid spells a card counts ([`vellum_card::Tally::SpellsPaidFrom`]),
    /// with the place of its count ([`State::count_at`]).
    #[inline]
    pub fn paid_from(&self) -> &[(Subtype, u8)] {
        &self.paid_from
    }
}

impl<L: Layout> State<L> {
    /// How many spells `player` cast this turn for which at least one mana from a permanent of
    /// `subtype` was spent ([`vellum_card::Tally::SpellsPaidFrom`]).
    pub fn spells_paid_from(&self, t: &GameTable, subtype: Subtype, player: Seat) -> L::Count {
        (t.tallies().paid_from().iter())
            .find(|(counted, _)| *counted == subtype)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Counts the spell in `slot`, just cast by `player`, once for each subtype tracked by
    /// [`vellum_card::Tally::SpellsPaidFrom`] from which at least one mana was spent to cast it.
    /// Zero work in any game that tracks none.
    #[inline]
    pub fn note_paid_from(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), crate::fixed::Full> {
        if t.tallies().paid_from().is_empty() {
            return Ok(());
        }
        self.record_paid_from(t, player, slot)
    }

    #[cold]
    #[inline(never)]
    fn record_paid_from(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), crate::fixed::Full> {
        for &(subtype, place) in t.tallies().paid_from() {
            let Some(mark) = t.mana_mark(crate::mana_memory::marks::ManaMark::Subtype(subtype))
            else {
                continue;
            };
            if !self.mana_spent_from(slot, mark).is_zero() {
                self.count_at(t, place, player, L::Count::ONE)?;
            }
        }
        Ok(())
    }
}
