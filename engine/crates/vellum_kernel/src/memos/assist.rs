//! That the cast of a card with assist was undone ([`Memo::AssistUndone`]), and who helped to pay for
//! a spell ([`Memo::AssistedBy`]).
//!
//! Implements: none. Stores what offers of casts and triggered abilities ask of assist.

use super::Memo;
use super::kinds::Kinds;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Notes that the cast of the card in `slot` was undone while its caster could pay with `mana`
    /// mana, instead of what was noted of an earlier one.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_undone_assist(&mut self, slot: L::Slot, mana: u8) -> Result<(), Full> {
        let done = (self.memos).end(|e| e.slot != slot || !matches!(e.memo, Memo::AssistUndone(_)));
        self.settle_ended(done);
        self.remember(slot, Memo::AssistUndone(mana))
    }

    /// The mana that the player who last cast the card in `slot` could pay with, where that cast
    /// was undone and nobody has passed priority since.
    #[inline]
    pub fn undone_assist(&self, slot: L::Slot) -> Option<u8> {
        self.memos.find(Kinds::DRAWN, slot, |memo| {
            if let Memo::AssistUndone(mana) = memo {
                Some(mana)
            } else {
                None
            }
        })
    }

    /// Notes that `player` spent mana to cast the spell in `slot`, as the player its caster chose for
    /// assist.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_assisted_by(&mut self, slot: L::Slot, player: Seat, mana: u8) -> Result<(), Full> {
        self.remember(slot, Memo::AssistedBy(player, mana))
    }

    /// The player other than its caster who spent mana to cast the spell in `slot`, if one did, and how much
    /// they spent.
    #[inline]
    pub fn assisted_by(&self, slot: L::Slot) -> Option<(Seat, u8)> {
        self.memos.find(Kinds::MANA_SPENT, slot, |memo| {
            if let Memo::AssistedBy(player, mana) = memo {
                Some((player, mana))
            } else {
                None
            }
        })
    }

    /// Forgets every undone cast ([`State::undone_assist`]), as a player passes priority.
    #[inline]
    pub fn forget_undone_assists(&mut self) {
        if self.memos.kinds.0 & Kinds::DRAWN != 0 {
            let done = (self.memos).end(|e| !matches!(e.memo, Memo::AssistUndone(_)));
            self.settle_ended(done);
        }
    }
}
