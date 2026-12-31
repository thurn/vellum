//! What the card table refuses of a change to what spells cost.

use super::{Checked, Scope, both};
use crate::continuous::{Governed, SpellCost};
use crate::filter::Filter;
use crate::ids::Zone;

impl Scope<'_> {
    /// Whether a cost of life for what a spell targets ([`SpellCost::Life`]) is some life, said by
    /// a static ability of spells that have a target. True of any other change.
    pub(super) const fn target_life_checked(self, what: Governed) -> bool {
        let Governed::SpellCosts {
            spells,
            change: SpellCost::Life(life),
            ..
        } = what
        else {
            return self.life_per_target_checked(what);
        };
        life > 0
            && spells.needs_a_target()
            && matches!(self.ability.kind(), crate::AbilityKind::Static)
    }

    /// Whether a cost of life for each target ([`SpellCost::LifePerTarget`]) is some life, said
    /// by a spell's own static ability that works only on the stack, of that spell. True of any
    /// other change.
    const fn life_per_target_checked(self, what: Governed) -> bool {
        let Governed::SpellCosts {
            spells,
            change: SpellCost::LifePerTarget(life),
            nth,
        } = what
        else {
            return true;
        };
        let zones = self.ability.zones();
        life > 0
            && nth.is_none()
            && matches!(spells, Filter::Any)
            && matches!(self.ability.kind(), crate::AbilityKind::Static)
            && zones.contains(Zone::Stack)
            && crate::ZoneSet::STACK.includes(zones)
    }

    /// Whether a change for each target is a permanent's, of every spell: the spell's own
    /// ability has strive, and the nth spell of a turn is counted before anything is targeted.
    /// True of any other change.
    pub(super) const fn per_target_checked(self, what: Governed) -> bool {
        let Governed::SpellCosts { change, nth, .. } = what else {
            return true;
        };
        matches!(change, SpellCost::LifePerTarget(_))
            || !change.counts_targets()
            || nth.is_none() && !self.ability.zones().contains(Zone::Stack)
    }

    /// Whether a reduction for who controls a target ([`SpellCost::LessIfTargetController`]) is a
    /// spell's own, made by a static ability that works only on the stack, takes some mana off
    /// and says what is targeted. True of any other change.
    pub(super) const fn target_controller_checked(self, what: Governed) -> bool {
        let Governed::SpellCosts {
            spells,
            change: SpellCost::LessIfTargetController { amount, .. },
            nth,
        } = what
        else {
            return true;
        };
        let zones = self.ability.zones();
        amount > 0
            && nth.is_none()
            && matches!(spells, Filter::Targets { .. })
            && matches!(self.ability.kind(), crate::AbilityKind::Static)
            && zones.contains(Zone::Stack)
            && crate::ZoneSet::STACK.includes(zones)
    }

    /// The check of a change by an amount that is read as each spell's cost is determined, or by the
    /// permanents an affinity counts. `None` for any other change.
    pub(super) const fn counted_spell_cost(self, what: Governed) -> Option<Checked> {
        let Governed::SpellCosts { spells, change, .. } = what else {
            return None;
        };
        let counted = if let SpellCost::MoreBy(amount)
        | SpellCost::LessByForKind(_, amount)
        | SpellCost::LessByItsOwn(amount)
        | SpellCost::LessManaForEach((_, amount)) = change
        {
            self.amount(amount)
        } else if let SpellCost::NextAffinity(permanents) = change {
            self.filter(permanents)
        } else {
            return None;
        };
        Some(both(self.spell_filter(&spells), counted))
    }
}
