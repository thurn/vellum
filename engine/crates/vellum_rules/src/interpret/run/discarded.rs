//! What the instructions to discard of a resolution keep for the instructions after them
//! ([`vellum_card::Objects::Discarded`]).
//!
//! Implements: none. The discard module declares the rules of discarding (CR 701.9).

use super::Run;
use crate::bitboard::Bitboard;
use crate::interpret::Outcome;
use crate::layout::Layout;
use crate::table::Capability;

impl<L: Layout> Run<'_, '_, L> {
    /// [`Run::keep_discarded`] of what `outcome` acted on, in a game with a card that reads it.
    pub(crate) fn note_discarded(&mut self, outcome: &Outcome<L>) {
        if self.game.table.can(Capability::ReadsKeptObjects) {
            self.keep_discarded(outcome.objects);
        }
    }

    /// Keeps `discarded`, where they are now, as what the last instruction to discard
    /// discarded ([`Objects::Discarded`]).
    pub(crate) fn keep_discarded(&mut self, discarded: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.registers.discarded = discarded.fold(Vec::new(), |mut kept, slot| {
            kept.push(s.object_ref(slot));
            kept
        });
    }
}
