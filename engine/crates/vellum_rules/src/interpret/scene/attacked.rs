//! Whom the creature that an ability is about attacks, as "deals 1 damage to the player or
//! planeswalker it's attacking" asks ([`vellum_card::Recipients::AttackedBy`]).
//!
//! Implements: none. The combat module declares the rules of attacking (see CR 508.1b).

use vellum_card::{Objects, Types};

use super::Scene;
use crate::layout::Layout;
use crate::state::AttackTarget;

impl<L: Layout> Scene<'_, L> {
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
        s.carried_group(info)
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
}
