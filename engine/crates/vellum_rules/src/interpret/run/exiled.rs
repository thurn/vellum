//! What a resolution has exiled, for the instructions that follow.
//!
//! Implements: none. The exile rules are those of the exile actions.

use super::Run;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, Zone};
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

    /// Keeps a last-known row of each permanent among `leaving`, which an instruction is about
    /// to exile, and returns their references (see CR 608.2h). Empty in a game with no card that
    /// asks what was exiled.
    pub(crate) fn permanents_to_exile(
        &mut self,
        leaving: Bitboard<L::Slot>,
    ) -> Result<Vec<ObjectRef<L>>, Full> {
        let mut refs = Vec::new();
        if !self.game.table.can(Capability::ReadsDestroyed) {
            return Ok(refs);
        }
        let game = &mut *self.game;
        for slot in game
            .state
            .in_game_order(game.table, leaving)?
            .iter()
            .copied()
        {
            let object = game.state.object_ref(slot);
            if let Some(permanent) = game.state.permanent(object) {
                game.state.record_last_known(permanent)?;
                refs.push(object);
            }
        }
        Ok(refs)
    }

    /// Keeps those of `refs`, from [`Run::permanents_to_exile`], that were exiled.
    pub(crate) fn keep_exiled_permanents(&mut self, refs: &[ObjectRef<L>]) {
        let s = &*self.game.state;
        self.registers.exiled_permanents.extend(
            refs.iter()
                .copied()
                .filter(|&o| !s.is_current(o) && s.object(o.slot).zone() == Zone::Exile),
        );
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
