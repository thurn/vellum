//! What a resolution has exiled, for the instructions that follow.
//!
//! Implements: none. The exile rules are those of the exile actions.

use super::Run;
use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, Zone};
use crate::table::Capability;
use vellum_card::Objects;
use vellum_kernel::Number as _;

impl<L: Layout> Run<'_, '_, L> {
    /// Adds `exiled`, where they are now, to what the effect has exiled
    /// ([`Objects::ExiledThisWay`]).
    pub(crate) fn keep_exiled(&mut self, exiled: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        if !self.game.table.can(Capability::ReadsKeptObjects) {
            return;
        }
        for slot in exiled.one_per_stack().sorted(|slot| slot) {
            self.registers.exiled.push(s.object_ref(slot));
        }
        if self.game.table.can(Capability::ReadsMovedForPlayer) {
            self.keep_moved_for(exiled);
        }
    }

    /// Notes whom each of `exiled` was exiled for ([`Objects::MovedForPlayer`]): the player a
    /// [`Effect::ForEachPlayer`](vellum_card::Effect::ForEachPlayer) is being done for, and
    /// otherwise who controlled it as it left (see CR 608.2h).
    #[cold]
    #[inline(never)]
    fn keep_moved_for(&mut self, exiled: Bitboard<L::Slot>) {
        let taker = self.taker();
        let s = &*self.game.state;
        for slot in exiled.one_per_stack().sorted(|slot| slot) {
            let player = self.registers.that_player.unwrap_or_else(|| {
                (s.players().in_seat_order())
                    .find(|player| self.registers.controlled[player.index()].contains(slot))
                    .unwrap_or(taker)
            });
            self.registers.moved_for.push((player, s.object_ref(slot)));
        }
    }

    /// The objects `objects` names that an instruction to exile them exiles: those the
    /// resolving spell or ability can exile ([`Run::without_protected_tokens`]). One in exile
    /// already counts (see CR 406.7): "If an object in the exile zone becomes exiled, it
    /// doesn't change zones, but it becomes a new object that has just been exiled." So "if
    /// you do" holds for a milled card that a replacement had put there.
    pub(crate) fn to_exile(&self, objects: Objects) -> Bitboard<L::Slot> {
        self.without_protected_tokens(self.scene().objects(objects))
    }

    /// Those of `objects` that the resolving spell or ability can have sacrificed or exiled
    /// ([`rule_change::without_protected_tokens`]).
    #[inline]
    pub(crate) fn without_protected_tokens(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        let resolving = &self.resolution().entry;
        rule_change::without_protected_tokens(self.state(), self.scene().t, resolving, objects)
    }

    /// Those of `permanents` that the resolving spell or ability can have sacrificed: not one that
    /// can't be ([`rule_change::cant_be_sacrificed`]), nor one that
    /// [`Run::without_protected_tokens`] takes out.
    pub(crate) fn sacrificable(&self, permanents: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        let able = rule_change::sacrificable(self.state(), self.scene().t, permanents);
        self.without_protected_tokens(able)
    }

    /// Keeps a last-known row of each permanent among `leaving`, which an instruction is about
    /// to exile, and returns their references, each with how many permanents it stands for (see
    /// CR 608.2h). Empty in a game with no card that
    /// asks what was exiled.
    pub(crate) fn permanents_to_exile(
        &mut self,
        leaving: Bitboard<L::Slot>,
    ) -> Result<Vec<(ObjectRef<L>, u64)>, Full> {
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
                game.state.record_last_known(game.table, permanent)?;
                refs.push((object, crate::combat::damage::tokens_of(game.state, object)));
            }
        }
        Ok(refs)
    }

    /// Keeps the permanents that reached exile and counts those that were nontokens
    /// as they left (see CR 608.2h).
    pub(crate) fn keep_exiled_permanents(&mut self, refs: &[(ObjectRef<L>, u64)]) -> L::Count {
        let s = &*self.game.state;
        let mut nontokens = 0;
        for &(object, tokens) in refs {
            if !s.is_current(object) && s.object(object.slot).zone() == Zone::Exile {
                self.registers.exiled_permanents.push((object, tokens));
                if s.last_known(object).is_some_and(|row| !row.is_token()) {
                    nontokens += 1;
                }
            }
        }
        L::Count::try_from_i64(nontokens).expect("one permanent per slot fits in the count")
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
            .one_per_stack()
            .sorted(|slot| slot)
        {
            self.registers.put_into_graveyard.push(s.object_ref(slot));
        }
    }

    /// Records that `player` chose the card name `value` in this resolution
    /// ([`vellum_card::Objects::RevealedAsNamed`]), in a game with a card that reads what was
    /// revealed: in any other, the list would only allocate.
    pub(crate) fn note_named(
        &mut self,
        player: Seat,
        value: vellum_kernel::chosen::ChosenValue<L>,
    ) {
        if self.game.table.can(Capability::ReadsRevealed) {
            self.registers.named.push((player, value));
        }
    }

    /// Records that `player` revealed `cards` in this resolution, for the instructions after the
    /// one that revealed them ([`vellum_card::Objects::RevealedBy`]).
    pub(crate) fn note_revealed(&mut self, player: Seat, cards: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.registers.revealed.extend(
            cards
                .one_per_stack()
                .sorted(|slot| slot)
                .into_iter()
                .map(|slot| (player, s.object_ref(slot))),
        );
    }
}
