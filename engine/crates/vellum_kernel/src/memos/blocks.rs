//! Which attackers are unblocked ([`vellum_card::Filter::Unblocked`]), and which creatures are
//! in a block with one another ([`vellum_card::Filter::InCombatWith`]): by
//! their combat roles while both are on the battlefield, and by what the one still there
//! remembers once the other has left ([`Memo::WasBlocking`], [`Memo::WasBlockedBy`]).
//!
//! Implements: none. The rules' combat module declares the blocks.

use vellum_card::{CombatSide, TurnStep};

use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::object::{CombatRole, ObjectRef};
use crate::pending::{ManaActionStart, Pending};
use crate::reference::Permanent;
use crate::stack::TriggerInfo;
use crate::state::{AttackTarget, State};

use super::{Kinds, Link, Memo};

impl<L: Layout> State<L> {
    /// Keep the pairs as declared, after banding. See CR 509.1h: "An attacking creature with
    /// one or more creatures declared as blockers for it becomes a blocked creature". Removing
    /// it from combat ends its role (see CR 506.4), but does not undo that event.
    #[cold]
    pub fn remember_block_pairs(&mut self) -> Result<(), Full> {
        for i in 0..self.battlefield.len() {
            let blocker = self.battlefield.as_slice()[i];
            let attackers = self.object(blocker).blocked_attackers();
            for attacker in attackers.iter() {
                let link = Link::to(self.object_ref(blocker));
                self.remember(attacker, Memo::BlockedEarlierBy(link))?;
            }
        }
        Ok(())
    }

    /// Records that `blocker` blocked `attacker` during this combat (see CR 509.1h).
    #[cold]
    pub fn remember_block_pair(
        &mut self,
        blocker: crate::reference::Permanent<L>,
        attacker: crate::reference::Permanent<L>,
    ) -> Result<(), Full> {
        let memo = Memo::BlockedEarlierBy(Link::to(self.object_ref(blocker.slot())));
        if self.memos.has(Kinds::CONVOKED, attacker.slot(), memo) {
            return Ok(());
        }
        self.remember(attacker.slot(), memo)
    }

    /// Has the blocking creature `blocker` stop blocking `from` and block `to`, a blocked attacking
    /// creature, instead ([`vellum_card::CombatEffect::ExchangeBlockers`]). It blocks whatever else
    /// it did. `from` stays blocked, even with no creature left that blocks it (see CR 509.1h).
    #[cold]
    #[inline(never)]
    pub fn block_instead(
        &mut self,
        blocker: Permanent<L>,
        from: Permanent<L>,
        to: Permanent<L>,
    ) -> Result<(), Full> {
        debug_assert!(self.object(to.slot()).is_blocked());
        let CombatRole::Blocking { attackers, .. } = &mut self.object_mut(blocker.slot()).combat
        else {
            unreachable!("a creature that stops blocking another is blocking");
        };
        attackers.remove(from.slot());
        attackers.insert(to.slot())?;
        self.blocks_changed();
        Ok(())
    }

    /// Whether any creature other than `blocker` has blocked `attacker` in this combat, even one
    /// that has left combat or the battlefield since (see CR 509.1h).
    #[cold]
    pub fn was_blocked_by_other_this_combat(
        &self,
        attacker: L::Slot,
        blocker: ObjectRef<L>,
    ) -> bool {
        let this_blocker = Link::to(blocker);
        self.memos.of(Kinds::CONVOKED).iter().any(|e| {
            e.slot == attacker
                && matches!(e.memo, Memo::BlockedEarlierBy(link) if link != this_blocker)
        })
    }

    /// The same attacking objects still on the battlefield. The link names the original
    /// blocker even after it leaves (see CR 608.2h: "the effect uses the object's last
    /// known information").
    #[cold]
    pub fn blocked_earlier_by(&self, blocker: ObjectRef<L>) -> crate::bitboard::Bitboard<L::Slot> {
        let memo = Memo::BlockedEarlierBy(Link::to(blocker));
        self.memos.remembering(Kinds::CONVOKED, memo)
    }

    /// Has every two creatures now in a block with each other remember it for the turn
    /// ([`Memo::InBlockThisTurnWith`]), once the declaration is complete and banding has spread it.
    #[cold]
    #[inline(never)]
    pub fn remember_blocks_this_turn(&mut self) -> Result<(), Full> {
        for i in 0..self.battlefield.len() {
            let blocker = self.battlefield.as_slice()[i];
            for attacker in self.object(blocker).blocked_attackers().iter() {
                self.remember_block_this_turn(blocker, attacker)?;
            }
        }
        Ok(())
    }

    /// Has the creatures in `blocker` and `attacker` remember for the turn that they were in a block
    /// with each other. A pair that was already in one this turn adds nothing.
    #[cold]
    pub fn remember_block_this_turn(
        &mut self,
        blocker: L::Slot,
        attacker: L::Slot,
    ) -> Result<(), Full> {
        for (slot, other) in [(blocker, attacker), (attacker, blocker)] {
            let memo = Memo::InBlockThisTurnWith(Link::to(self.object_ref(other)));
            if !self.memos.has(Kinds::CONVOKED, slot, memo) {
                self.remember(slot, memo)?;
            }
        }
        Ok(())
    }

    /// The creatures still on the battlefield that blocked `creature` or that it blocked this turn,
    /// in any combat. `creature` may have left since: the link names it as it was then (see
    /// CR 608.2h: "the effect uses the object's last known information").
    #[cold]
    pub fn in_block_this_turn_with(
        &self,
        creature: ObjectRef<L>,
    ) -> crate::bitboard::Bitboard<L::Slot> {
        let memo = Memo::InBlockThisTurnWith(Link::to(creature));
        self.memos.remembering(Kinds::CONVOKED, memo)
    }

    /// What `of_one` gives of every object the delayed ability with `info` carries, including one
    /// that is no longer that object (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub fn of_each_carried(
        &self,
        info: TriggerInfo<L>,
        of_one: &dyn Fn(ObjectRef<L>) -> crate::bitboard::Bitboard<L::Slot>,
    ) -> crate::bitboard::Bitboard<L::Slot> {
        self.each_carried(info)
            .fold(crate::bitboard::Bitboard::EMPTY, |all, object| {
                all | of_one(object)
            })
    }

    #[cold]
    pub(crate) fn forget_block_pairs(&mut self) {
        let done = self
            .memos
            .end(|e| !matches!(e.memo, Memo::BlockedEarlierBy(_)));
        self.settle_ended(done);
    }

    /// Whether the permanent in `slot` is on `side` of a block with the one in `other`, as their
    /// roles in combat are now (see [CR 509.1g]): a blocking creature "remains a blocking creature
    /// until it's removed from combat or the combat phase ends, whichever comes first."
    ///
    /// [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
    #[cold]
    #[inline(never)]
    pub fn is_in_block_with(&self, slot: L::Slot, side: CombatSide, other: L::Slot) -> bool {
        side.blocks() && self.object(slot).blocks(other)
            || side.is_blocked() && self.object(other).blocks(slot)
    }

    /// Whether the permanent in `slot` is an unblocked attacking creature (see [CR 509.1h]): "one
    /// with no creatures declared as blockers for it becomes an unblocked creature. This remains
    /// unchanged until the creature is removed from combat, an effect says that it becomes
    /// blocked or unblocked, or the combat phase ends". Before blockers are declared no attacker
    /// is either, so only the steps from declare blockers to the end of combat have one, and the
    /// first of them has one only once every defending player has declared.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    #[cold]
    #[inline(never)]
    pub fn is_unblocked(&self, slot: L::Slot) -> bool {
        let o = self.object(slot);
        // A mana ability that asks something pauses the payment of a cost to block, and a creature
        // turned face up as it is tapped for that cost may ask its form.
        let declaring = matches!(
            self.pending(),
            Pending::DeclareBlockers { .. }
                | Pending::PayingToBlock { .. }
                | Pending::PayingPartsToBlock { .. }
        ) || matches!(self.pending(), Pending::ManaAction(action)
        if matches!(
            action.start,
            ManaActionStart::Blocking(..)
                | ManaActionStart::DeclaringBlockers(..)
                | ManaActionStart::BlockingWithParts(..)
        ));
        o.is_attacking()
            && !o.is_blocked()
            && !declaring
            && matches!(
                self.turn().step(),
                TurnStep::DeclareBlockers
                    | TurnStep::FirstStrikeDamage
                    | TurnStep::CombatDamage
                    | TurnStep::EndOfCombat
            )
    }

    /// Whether `this` is on `side` of a block with `other`. When one of the two has left the
    /// battlefield, whether it was as that one left (see [CR 608.2h]): "if it's no longer in that
    /// zone ... the effect uses the object's last known information." False when both have left.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub fn in_combat_with(
        &self,
        this: ObjectRef<L>,
        side: CombatSide,
        other: ObjectRef<L>,
    ) -> bool {
        self.in_block(Link::to(this), side, Link::to(other))
    }

    /// Whether `this` attacks the same player, planeswalker or battle as the object `x` stands for
    /// ([`crate::filter::object_as_x`]), both on the battlefield now. A creature removed from
    /// combat attacks nothing, so it matches none (see CR 506.4).
    pub fn attacks_same_as_x(&self, this: ObjectRef<L>, x: u32) -> bool {
        Link::of_x(x).is_some_and(|other: Link<L>| {
            let there = self.object(other.slot);
            there.on_battlefield()
                && other.is(self.object_ref(other.slot))
                && self.attack_the_same(this.slot, other.slot)
        })
    }

    /// Whether the permanents in `a` and `b` are attacking one player, planeswalker or battle.
    pub fn attack_the_same(&self, a: L::Slot, b: L::Slot) -> bool {
        match (
            self.object(a).attack_target(),
            self.object(b).attack_target(),
        ) {
            (Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_)), _) => false,
            (Some(a), Some(b)) => a == b,
            _ => false,
        }
    }

    /// [`State::in_combat_with`] of the object `x` stands for ([`crate::filter::object_as_x`]).
    pub fn in_combat_with_x(&self, this: ObjectRef<L>, side: CombatSide, x: u32) -> bool {
        Link::of_x(x).is_some_and(|other| self.in_block(Link::to(this), side, other))
    }

    #[cold]
    #[inline(never)]
    fn in_block(&self, this: Link<L>, side: CombatSide, other: Link<L>) -> bool {
        let here = |link: Link<L>| {
            self.object(link.slot).on_battlefield() && link.is(self.object_ref(link.slot))
        };
        let remembers = |link: Link<L>, memo| self.memos.has(Kinds::CONVOKED, link.slot, memo);
        match (here(this), here(other)) {
            (true, true) => self.is_in_block_with(this.slot, side, other.slot),
            (true, false) => {
                side.blocks() && remembers(this, Memo::WasBlocking(other))
                    || side.is_blocked() && remembers(this, Memo::WasBlockedBy(other))
            }
            (false, true) => {
                side.blocks() && remembers(other, Memo::WasBlockedBy(this))
                    || side.is_blocked() && remembers(other, Memo::WasBlocking(this))
            }
            (false, false) => false,
        }
    }

    /// Has each creature in a block with the permanent in `slot`, which is about to leave the
    /// battlefield, remember it, for the abilities that ask about it once it has left
    /// ([`State::in_combat_with`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn record_blocks(&mut self, slot: L::Slot) -> Result<(), Full> {
        if self.permanent_at(slot).is_none() {
            return Ok(());
        }
        let leaving = Link::to(self.object_ref(slot));
        for i in 0..self.battlefield.len() {
            let other = self.battlefield.as_slice()[i];
            let memo = if self.object(other).blocks(slot) {
                Memo::WasBlocking(leaving)
            } else if self.object(slot).blocks(other) {
                Memo::WasBlockedBy(leaving)
            } else {
                continue;
            };
            if !self.memos.has(Kinds::CONVOKED, other, memo) {
                self.remember(other, memo)?;
            }
        }
        Ok(())
    }
}
