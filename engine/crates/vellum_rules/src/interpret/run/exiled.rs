//! What a resolution has exiled, for the instructions that follow.
//!
//! Implements: none. The exile rules are those of the exile actions.

use super::Run;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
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

    /// Adds the cards of `moved` that reached a graveyard to what the effect put into a
    /// graveyard ([`Objects::PutIntoGraveyardThisWay`]).
    pub(crate) fn keep_put_into_graveyard(&mut self, moved: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        if !self.game.table.can(Capability::ReadsKeptObjects) {
            return;
        }
        for slot in moved
            .filter(|slot| s.object(slot).zone() == Zone::Graveyard)
            .sorted(|slot| slot)
        {
            self.registers.put_into_graveyard.push(s.object_ref(slot));
        }
    }

    /// Records that `player` revealed `cards` in this resolution, for the instructions after the
    /// one that revealed them ([`vellum_card::Objects::RevealedBy`]).
    pub(crate) fn note_revealed(&mut self, player: Seat, cards: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.registers.revealed.extend(
            cards
                .sorted(|slot| slot)
                .into_iter()
                .map(|slot| (player, s.object_ref(slot))),
        );
    }
}
