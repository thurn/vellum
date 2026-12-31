//! Whom the creature that an ability is about attacks, as "deals 1 damage to the player or
//! planeswalker it's attacking" asks ([`vellum_card::Recipients::AttackedBy`]), and whether it
//! attacked with others this combat ([`vellum_card::Condition::AttackedAlongside`]). What a player
//! did with a permanent this turn that a card exiled with it remembers too: attacked with it
//! ([`vellum_card::Condition::AttackedWithThis`]) or put a lore counter on it.
//!
//! Implements: none. The combat module declares the rules of attacking (see CR 508.1b).

use vellum_card::{Objects, PlayerDesignation, Players, Types};

use super::Scene;
use crate::layout::Layout;
use crate::state::AttackTarget;

impl<L: Layout> Scene<'_, L> {
    /// Whether no creature but what `names` names attacks the player that the ability's attacking
    /// creature attacked ([`vellum_card::Condition::AttackingThatPlayerAlone`]). That player was
    /// recorded as the ability triggered, so a creature that has left combat since still has one (see
    /// CR 508.5). Each token of a stack is a creature of its own.
    #[cold]
    #[inline(never)]
    pub(super) fn attacks_that_player_alone(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        let attacked = self.players(Players::DefendingPlayer);
        let mut attackers = (self.s.battlefield().iter()).filter(|&&slot| {
            matches!(self.s.object(slot).attack_target(),
                Some(AttackTarget::Player(player)) if attacked.contains(player))
        });
        attackers.all(|&slot| objects.contains(slot) && self.s.multiplicity(slot) == 1)
    }

    /// Whether no opponent of the ability's controller has more life than the player its creature
    /// attacked: "If no opponent has more life than that player". The trigger recorded that player,
    /// so a creature that has left combat since still has one (see CR 508.5). Life is read as it is
    /// now, both as the ability triggers and as it resolves. See CR 603.4: "When the trigger event
    /// occurs, the ability checks whether the stated condition is true." The controller is no
    /// opponent of their own, and a planeswalker has no life total to compare.
    #[cold]
    #[inline(never)]
    pub(super) fn defender_at_max_opponent_life(&self) -> bool {
        let life = |player| self.s.player(player).life();
        let Some(defender) = self.players(Players::DefendingPlayer).sole() else {
            return false;
        };
        let attacked = life(defender);
        !(self.s.opponents_of(self.you())).any(|opponent| life(opponent) > attacked)
    }

    /// Whether what `names` names was declared as an attacker this combat, with at least `others`
    /// other creatures, whatever became of any of them. The source of an ability that has left is
    /// asked as it last existed when the condition is checked again (see CR 603.4, see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn attacked_alongside(&self, names: Objects, others: u8) -> bool {
        let attacked = if names == Objects::This && self.source().is_none() {
            (self.subject.of.source)
                .and_then(|source| self.s.last_known(source))
                .is_some_and(crate::state::LastKnown::attacked_this_combat)
        } else {
            let objects = self.objects(names);
            !objects.is_empty() && objects.all(|slot| self.s.attacked_this_combat(slot))
        };
        attacked && self.s.attacked_with_others(self.t, others)
    }

    /// The player or planeswalker that the creature `attacker` names attacks, `None` for a battle
    /// and once the planeswalker is gone. While the creature attacks, that is what it attacks now.
    /// Once it has left combat it is what the ability recorded as it triggered
    /// (`stack::trigger::attacked`), its last known information (see [CR 608.2h]): "if it's no
    /// longer in that zone ... the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(crate) fn attacked_by(&self, attacker: Objects) -> Option<AttackTarget<L>> {
        let s = self.s;
        let info = self.subject.info;
        let creature = if attacker == Objects::This {
            self.subject.of.source?
        } else {
            info.object?
        };
        if s.is_current(creature)
            && let Some(target) = s.object(creature.slot).attack_target()
        {
            return match target {
                AttackTarget::Player(_) | AttackTarget::Planeswalker(_) => Some(target),
                AttackTarget::Battle(_)
                | AttackTarget::Removed
                | AttackTarget::RemovedPlaneswalker(_) => None,
            };
        }
        if !info.carries_group() {
            return Some(AttackTarget::Player(info.player()));
        }
        // The creature itself stands for a planeswalker that was already out of combat.
        s.each_token(s.carried_group(info))
            .sole()
            .filter(|&attacked| {
                attacked != creature.slot
                    && s.permanent_at(attacked).is_some()
                    // One whose controller changed was removed from combat (see CR 506.4c).
                    && s.controller(attacked) == self.event_player()
                    && s.derived(attacked).types.contains(Types::PLANESWALKER)
            })
            .map(AttackTarget::Planeswalker)
    }

    /// Whether one of `players` attacked with this creature this turn, or of a card in exile, with
    /// the creature it was exiled with. Noted as each attacker was declared, on it and on those
    /// cards (`State::count_attack_for_exiled`). Only the active player attacks (see CR 508.1).
    pub(super) fn attacked_with_this(&self, players: Players) -> bool {
        let attacked = if self.source().is_none() {
            (self.subject.of.source)
                .and_then(|source| self.s.last_known(source))
                .is_some_and(crate::state::LastKnown::attacked_this_turn)
        } else {
            let this = self.objects(Objects::This);
            !this.is_empty() && this.all(|slot| self.s.attacked_this_turn(slot))
        };
        attacked && self.players(players).contains(self.s.turn().active())
    }

    /// Whether one of `players` put a lore counter this turn on each of the objects `names` names.
    /// A Saga remembers each player who did, and so does each card exiled with it, in a game with a
    /// card that asks (`vellum_kernel`'s `Capability::LorePutBy`). The definition check admits no
    /// other kind of counter.
    pub(super) fn lore_put(&self, players: Players, names: Objects) -> bool {
        let objects = self.objects(names);
        let mut who = self.players(players).in_seat_order();
        !objects.is_empty() && who.any(|by| objects.all(|slot| self.s.lore_put_by(slot, by)))
    }

    /// Whether the ability's source, which has left, was attacking one of `players` as it last
    /// existed (see CR 608.2h). The player it attacked is the one its trigger recorded.
    #[cold]
    #[inline(never)]
    pub(super) fn gone_source_attacked(&self, players: Players) -> bool {
        (self.subject.of.source)
            .and_then(|gone| self.s.last_known(gone))
            .is_some_and(crate::state::LastKnown::was_attacking)
            && self.players(players).contains(self.event_player())
    }

    /// Whether a creature that the ability's controller controls attacks the player holding
    /// `designation` ([`vellum_card::Condition::AttackingDesignation`]), and not a planeswalker
    /// or battle of theirs (see CR 508.6).
    #[cold]
    #[inline(never)]
    pub(super) fn attacking_holder(&self, designation: PlayerDesignation) -> bool {
        self.s.holder(designation).is_some_and(|holder| {
            self.s.battlefield().iter().any(|&slot| {
                self.s.controller(slot) == self.you()
                    && matches!(self.s.object(slot).attack_target(),
                        Some(AttackTarget::Player(player)) if player == holder)
            })
        })
    }
}
