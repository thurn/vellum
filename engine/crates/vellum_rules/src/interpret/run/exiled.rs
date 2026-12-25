//! What a resolution has exiled, for the instructions that follow.
//!
//! Implements: none. The exile rules are those of the exile actions.

use super::Run;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::Zone;
use crate::table::Capability;

impl<L: Layout> Run<'_, '_, L> {
    /// Adds `exiled`, where they are now, to what the effect has exiled
    /// ([`Objects::ExiledThisWay`]).
    pub(crate) fn keep_exiled(&mut self, exiled: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        if !self.game.table.can(Capability::ReadsKeptObjects) {
            return;
        }
        for slot in exiled.sorted(|slot| slot) {
            self.registers.exiled.push(s.object_ref(slot));
        }
    }

    /// [`Run::keep_exiled`] of the cards of `found`, just found by a search, that it exiled.
    pub(crate) fn keep_found(&mut self, found: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.keep_exiled(found.filter(|slot| s.object(slot).zone() == Zone::Exile));
    }
}
