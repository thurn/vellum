//! What the instructions to discard of a resolution keep for the instructions after them
//! ([`vellum_card::Objects::Discarded`]), and the number of them that
//! [`vellum_card::Effect::WithSavedCount`] keeps across instructions that would lose it.
//!
//! Implements: none. The discard module declares the rules of discarding (CR 701.9).

use vellum_card::{Amount, Effect};

use super::Run;
use crate::card::Stop;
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

    /// Carries out `body` with `count`, found now, as what [`Amount::Carried`] reads in it
    /// (see CR 608.2h). A paused resolution runs again from its start with the same answers,
    /// so it finds the same number, and a `body` inside another puts the outer number back.
    #[cold]
    #[inline(never)]
    pub(super) fn with_saved_count(
        &mut self,
        count: &'static Amount,
        body: &'static Effect,
    ) -> Result<Outcome<L>, Stop> {
        let count = self.scene().amount(*count)?;
        let outer = self.registers.saved_count.replace(count);
        let done = self.carry_out(body);
        self.registers.saved_count = outer;
        done?;
        Ok(self.registers.outcome)
    }
}
