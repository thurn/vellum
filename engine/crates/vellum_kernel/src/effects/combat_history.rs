//! What happened in the combats of this turn that an effect asks about once they are over: which
//! creatures a blocker blocked, with who controlled each then
//! ([`vellum_card::Objects::BlockedThisTurnBy`], [`vellum_card::Players::ControllerWhenBlockedBy`],
//! [`vellum_card::TargetSpec::blocked_this_turn_by_target`]), and which creatures could have attacked
//! ([`vellum_card::Filter::CouldHaveAttackedThisTurn`]). And which attackers had to attack
//! ([`vellum_card::Condition::HadToAttackThisCombat`]), which ends with the combat phase.
//!
//! Each other is a [`TurnFact`] that ends as the next turn begins. Blocks are written only in a game with
//! [`crate::Capability::ReadsWhatBlocked`], and possible attackers only in one with
//! [`crate::Capability::ReadsPossibleAttackers`].
//!
//! Implements: none. The rules' combat module declares attackers and blockers.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;
use crate::store::Duration;

use super::damage_sources::TurnFact;
use super::{Affects, Continuous, Kinds, Payload};

impl<L: Layout> State<L> {
    /// Notes each block of the declaration, once it is complete and banding has spread it
    /// ([`State::note_blocked`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_blocks_this_turn(&mut self) -> Result<(), Full> {
        for i in 0..self.battlefield.len() {
            let blocker = self.battlefield.as_slice()[i];
            for attacker in self.object(blocker).blocked_attackers().iter() {
                self.note_blocked(blocker, attacker)?;
            }
        }
        Ok(())
    }

    /// Notes that the creature in `blocker` blocks the one in `attacker`, and who controls the
    /// attacker. A pair that was noted earlier this turn takes the player of now in place of the one
    /// it had: "the last time it became blocked by that Wall".
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_blocked(&mut self, blocker: L::Slot, attacker: L::Slot) -> Result<(), Full> {
        let by = self.object_ref(blocker);
        let met = self.object_ref(attacker);
        let player = self.controller(attacker);
        let on = Affects::Object {
            slot: by.slot,
            incarnation: by.incarnation,
        };
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::TurnFact(TurnFact::Blocked(noted, then)) = &mut e.payload
                && *noted == met
                && e.affected == on
            {
                *then = player;
                return Ok(());
            }
        }
        self.start_effect(
            self.card(blocker),
            Continuous::TurnFact(on, TurnFact::Blocked(met, player)),
            Duration::Indefinite,
        )
    }

    /// The attackers that `blocker` blocked this turn, in the order it first did, with the player
    /// who controlled each when it last did. None once `blocker` has left the battlefield.
    fn blocked_by(&self, blocker: ObjectRef<L>) -> impl Iterator<Item = (ObjectRef<L>, Seat)> {
        let on = Affects::Object {
            slot: blocker.slot,
            incarnation: blocker.incarnation,
        };
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter()).filter_map(move |e| {
            if let Payload::TurnFact(TurnFact::Blocked(attacker, player)) = e.payload
                && e.affected == on
            {
                Some((attacker, player))
            } else {
                None
            }
        })
    }

    /// The creatures that `blocker` blocked this turn, in any combat, and that are still the same
    /// objects.
    #[cold]
    #[inline(never)]
    pub fn blocked_this_turn_by(&self, blocker: ObjectRef<L>) -> Bitboard<L::Slot> {
        self.blocked_by(blocker)
            .filter(|&(attacker, _)| self.is_current(attacker))
            .map(|(attacker, _)| attacker.slot)
            .collect()
    }

    /// Who controlled the attacker that was in the slot `attacker` when `blocker` last blocked it
    /// this turn, though it may have left since. Of two objects that were in that slot, the later.
    #[cold]
    #[inline(never)]
    pub fn controller_when_blocked(
        &self,
        attacker: L::Slot,
        blocker: ObjectRef<L>,
    ) -> Option<Seat> {
        self.blocked_by(blocker)
            .filter(|&(met, _)| met.slot == attacker)
            .last()
            .map(|(_, player)| player)
    }

    /// Notes that a requirement to attack applied to the creature in `slot` as it was declared as an
    /// attacker, until the combat phase ends ([`vellum_card::Condition::HadToAttackThisCombat`]). Only
    /// in a game with [`crate::Capability::ReadsForcedAttacks`].
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_had_to_attack(&mut self, slot: L::Slot) -> Result<(), Full> {
        let creature = self.object_ref(slot);
        if self.had_to_attack(creature) {
            return Ok(());
        }
        self.start_effect(
            self.card(slot),
            Continuous::TurnFact(
                Affects::Player(self.controller(slot)),
                TurnFact::HadToAttack(creature),
            ),
            Duration::Indefinite,
        )
    }

    /// Whether `creature` had to attack in the combat phase in progress
    /// ([`State::note_had_to_attack`]), also once it has left the battlefield.
    pub fn had_to_attack(&self, creature: ObjectRef<L>) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.payload == Payload::TurnFact(TurnFact::HadToAttack(creature)))
    }

    /// Notes that the creature in `slot` could be declared as an attacker as this declare attackers
    /// step begins. Noted once, whatever a later combat of the turn finds.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_could_attack(&mut self, slot: L::Slot) -> Result<(), Full> {
        let creature = self.object_ref(slot);
        if self.could_have_attacked(creature) {
            return Ok(());
        }
        self.start_effect(
            self.card(slot),
            Continuous::TurnFact(
                Affects::Player(self.controller(slot)),
                TurnFact::CouldAttack(creature),
            ),
            Duration::Indefinite,
        )
    }

    /// Whether `creature` could have been declared as an attacker this turn
    /// ([`vellum_card::Filter::CouldHaveAttackedThisTurn`]), also once it has left.
    #[inline]
    pub fn could_have_attacked(&self, creature: ObjectRef<L>) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.payload == Payload::TurnFact(TurnFact::CouldAttack(creature)))
    }
}
