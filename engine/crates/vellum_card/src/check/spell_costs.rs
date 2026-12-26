//! What the card table refuses of a change to what spells cost.

use super::Scope;
use crate::continuous::{Governed, SpellCost};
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
            return true;
        };
        life > 0
            && spells.needs_a_target()
            && matches!(self.ability.kind(), crate::AbilityKind::Static)
    }

    /// Whether a change for each target is a permanent's, of every spell: the spell's own
    /// ability has strive, and the nth spell of a turn is counted before anything is targeted.
    /// True of any other change.
    pub(super) const fn per_target_checked(self, what: Governed) -> bool {
        let Governed::SpellCosts { change, nth, .. } = what else {
            return true;
        };
        !change.counts_targets() || nth.is_none() && !self.ability.zones().contains(Zone::Stack)
    }
}
