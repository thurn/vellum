//! That the cast of a card with assist was undone ([`Memo::AssistUndone`]).
//! Implements: none. Stores what keeps a player from proposing the same cast again at once.

use super::Memo;
use super::kinds::Kinds;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Notes that the cast of the card in `slot` was undone while its caster could pay with `mana`
    /// mana.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_undone_assist(&mut self, slot: L::Slot, mana: u8) -> Result<(), Full> {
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

    /// Forgets every undone cast ([`State::undone_assist`]), as a player passes priority.
    #[inline]
    pub fn forget_undone_assists(&mut self) {
        if self.memos.kinds.0 & Kinds::DRAWN != 0 {
            let done = (self.memos).end(|e| !matches!(e.memo, Memo::AssistUndone(_)));
            self.settle_ended(done);
        }
    }
}
