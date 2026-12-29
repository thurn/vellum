//! What an instruction keeps for the later instructions of the same effect.
//!
//! Implements: none. The references that read these cite their rules.

use super::Run;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::interpret::scene::Sacrificed;
use crate::layout::Layout;

impl<L: Layout> Run<'_, '_, L> {
    /// Keeps what an instruction sacrificed for the rest of the effect.
    pub(crate) fn keep_sacrificed(&mut self, sacrificed: Sacrificed<L>) {
        self.registers.sacrificed = Some(Box::new(sacrificed));
    }

    /// Keeps the total power and toughness of a group just chosen, for the rest of the effect
    /// ([`vellum_card::CopyChange::GroupPowerToughness`]).
    pub(crate) fn keep_group_pt(&mut self, totals: (i64, i64)) {
        self.registers.group_pt = Some(totals);
    }

    /// The totals [`Run::keep_group_pt`] kept.
    pub(crate) fn group_pt(&self) -> Option<(i64, i64)> {
        self.registers.group_pt
    }

    /// Keeps the permanents whose abilities an instruction countered
    /// ([`vellum_card::Objects::CounteredSources`]), and all those whose abilities it tried to counter
    /// ([`vellum_card::Objects::SourcesToCounter`]).
    pub(crate) fn keep_counter_sources(
        &mut self,
        countered: Bitboard<L::Slot>,
        named: Bitboard<L::Slot>,
    ) {
        self.registers.countered_sources = countered;
        self.registers.sources_to_counter = named;
    }

    /// Keeps the players who did not pay what an instruction offered each of them, for the rest of
    /// the effect ([`vellum_card::Players::Unpaid`]).
    pub(crate) fn keep_unpaid(&mut self, unpaid: PlayerSet) {
        self.registers.unpaid = unpaid;
    }

    /// Keeps the players who revealed the highest number and those who did not reveal the lowest, for
    /// the rest of the effect ([`vellum_card::Players::WithNumber`]).
    pub(crate) fn keep_number_ranks(&mut self, highest: PlayerSet, not_lowest: PlayerSet) {
        self.registers.highest_number = highest;
        self.registers.not_lowest_number = not_lowest;
    }

    /// Keeps the players an instruction to sacrifice or to discard found nothing for, for the
    /// rest of the effect ([`vellum_card::Players::Unable`]).
    pub(crate) fn keep_unable(&mut self, unable: PlayerSet) {
        self.registers.unable = unable;
    }

    /// Adds `tapped`, which an instruction to tap has just tapped, to what the effect has
    /// tapped ([`vellum_card::Objects::Tapped`]).
    pub(crate) fn keep_tapped(&mut self, tapped: L::Slot) {
        let tapped = self.game.state.object_ref(tapped);
        self.registers.tapped.push(tapped);
    }

    /// Keeps `milled`, where they are now, as what the last instruction to mill milled
    /// ([`vellum_card::Objects::Milled`]).
    pub(crate) fn keep_milled(&mut self, milled: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.registers.milled = milled.fold(Vec::new(), |mut kept, slot| {
            kept.push(s.object_ref(slot));
            kept
        });
    }

    /// Keeps how many cards a surveil left on top of a library, for the rest of the effect
    /// ([`vellum_card::Amount::KeptOnTop`]).
    pub(crate) fn keep_kept_on_top(&mut self, kept: L::Count) {
        self.registers.kept_on_top = kept;
    }

    /// Keeps cards among `destroyed` in a graveyard and pre-move refs that left (see CR 608.2h).
    pub(crate) fn keep_destroyed(
        &mut self,
        destroyed: Bitboard<L::Slot>,
        refs: &[(crate::state::ObjectRef<L>, u64)],
    ) {
        self.registers
            .keep_destroyed(self.game.state, destroyed, refs);
    }
}
