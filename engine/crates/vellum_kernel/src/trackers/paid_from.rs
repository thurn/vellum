//! Per-turn counts of spells cast using mana produced by a permanent of a given subtype
//! ([`vellum_card::Tally::SpellsPaidFrom`]), and which such mana the payment being made has spent
//! so far, for what triggers once it is complete
//! ([`vellum_card::ManaEvent::PaidFromSubtype`]). And how much mana the payment for an activated
//! ability has spent so far ([`vellum_card::ManaEvent::ActivatesSpending`]).
//!
//! Implements: none. Allocates and reads the per-player places for subtype-paid spells and marks.

use vellum_card::Subtype;

use super::places::Tallies;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;
use crate::table::GameTable;

/// How many different subtypes the cards of a game may count spells paid with mana from
/// ([`vellum_card::Tally::SpellsPaidFrom`]), each with a place for its count.
pub const PAID_FROM_PLACES: usize = 4;

/// The place of the marks of the payment each player is making ([`Tallies::payment_marks`]), and that
/// of the mana it has spent on an activated ability ([`Tallies::activation_mana`]).
pub(super) const PAYMENT_PLACES: usize = 2;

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

    /// Gives the marks of a payment a place, in a game with an ability that triggers on them.
    pub(super) fn place_payment_marks(&mut self, asked: bool) {
        if asked {
            let free = self.free().expect("a place for the marks of a payment");
            self.payment_marks = Some(free);
        }
    }

    /// Gives the mana spent on an activated ability a place, in a game with an ability that triggers
    /// on how much it was.
    pub(super) fn place_activation_mana(&mut self, asked: bool) {
        if asked {
            let free = self.free().expect("a place for the mana of an activation");
            self.activation_mana = Some(free);
        }
    }

    /// Where a player's payment for an activated ability counts the mana it spends
    /// ([`State::note_activation_mana`]): none in a game with no ability that triggers on how much
    /// it was.
    #[inline]
    pub fn activation_mana(&self) -> Option<u8> {
        self.activation_mana
    }

    /// Where a player's payment for a spell or an activated ability notes the marks of the mana
    /// it spends ([`State::note_payment_marks`]): none in a game with no ability that triggers on
    /// them.
    #[inline]
    pub fn payment_marks(&self) -> Option<u8> {
        self.payment_marks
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

    /// Notes that the payment `player` is making spent mana with each of `marks`, a bit each
    /// ([`GameTable::mana_marks_of_payments`]), until [`State::take_payment_marks`] reads them.
    pub fn note_payment_marks(
        &mut self,
        t: &GameTable,
        player: Seat,
        marks: u8,
    ) -> Result<(), crate::fixed::Full> {
        let Some(place) = t.tallies().payment_marks() else {
            return Ok(());
        };
        let row = self.trackers.counts[player.index()].as_mut();
        let noted = row
            .get_mut(usize::from(place))
            .ok_or(crate::fixed::Full::here())?;
        let before = u8::try_from(noted.to_i64()).unwrap_or(0);
        *noted = L::Count::from(before | marks);
        Ok(())
    }

    /// The marks noted of the payment `player` has just completed, a bit each, which are then
    /// forgotten. One load of the table in a game that notes none.
    #[inline]
    pub fn take_payment_marks(&mut self, t: &GameTable, player: Seat) -> u8 {
        let Some(place) = t.tallies().payment_marks() else {
            return 0;
        };
        let row = self.trackers.counts[player.index()].as_mut();
        let Some(noted) = row.get_mut(usize::from(place)) else {
            return 0;
        };
        let marks = u8::try_from(noted.to_i64()).unwrap_or(0);
        *noted = L::Count::ZERO;
        marks
    }

    /// Counts `spent` more mana that `player` has spent on the ability they are activating, until
    /// [`State::take_activation_mana`] reads it: a manual payment spends one mana at a time.
    ///
    /// # Errors
    ///
    /// [`Full`](crate::fixed::Full) if the layout's counts can't hold it.
    pub fn note_activation_mana(
        &mut self,
        t: &GameTable,
        player: Seat,
        spent: u64,
    ) -> Result<(), crate::fixed::Full> {
        let Some(place) = t.tallies().activation_mana() else {
            return Ok(());
        };
        let row = self.trackers.counts[player.index()].as_mut();
        let noted = row
            .get_mut(usize::from(place))
            .ok_or(crate::fixed::Full::here())?;
        *noted = L::Count::try_from_u64(spent)
            .and_then(|spent| noted.checked_add(spent))
            .ok_or(crate::fixed::Full::here())?;
        Ok(())
    }

    /// How much mana `player` spent on the ability they have just activated, which is then
    /// forgotten.
    pub fn take_activation_mana(&mut self, t: &GameTable, player: Seat) -> L::Count {
        let row = self.trackers.counts[player.index()].as_mut();
        (t.tallies().activation_mana())
            .and_then(|place| row.get_mut(usize::from(place)))
            .map_or(L::Count::ZERO, |noted| {
                std::mem::replace(noted, L::Count::ZERO)
            })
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
