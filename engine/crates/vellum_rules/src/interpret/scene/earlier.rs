//! Amounts that were settled earlier than the instruction that reads them: what a spell counted as
//! it was cast, and the damage a source has dealt this turn.
//!
//! Implements: none. Reads what the kernel's stores keep.

use vellum_card::{Amount, Players};
use vellum_kernel::Number as _;

use super::Scene;
use crate::layout::Layout;

impl<L: Layout> Scene<'_, L> {
    /// How much `amount` was as the resolving spell became cast. A copy of a spell remembers
    /// nothing, since it was not cast (see CR 707.10).
    #[cold]
    #[inline(never)]
    pub(super) fn amount_as_cast(&self, amount: &Amount) -> i64 {
        let of = &self.subject.of;
        self.source().map_or(0, |spell| {
            (self.s)
                .amount_as_cast(self.t, spell.slot, of.card, of.face, amount)
                .to_i64()
        })
    }

    /// How much damage the ability's source has dealt `players` this turn, all together: the
    /// source as it was, even once it has left (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_by_this(&self, players: Players) -> i64 {
        let Some(source) = self.subject.of.source else {
            return 0;
        };
        self.players(players)
            .in_seat_order()
            .map(|player| self.s.damage_dealt_to(source, player).to_i64())
            .sum()
    }

    /// How much damage the ability's source has dealt this turn to every player and permanent: the
    /// source as it was, even once it has left (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_by_this_in_all(&self) -> i64 {
        (self.subject.of.source).map_or(0, |source| self.s.damage_dealt_by(source).to_i64())
    }
}
