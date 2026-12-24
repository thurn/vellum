//! Which rules that change what a spell costs by what it targets can only raise the cost.
//!
//! Implements: none. Classifies the spell-cost rule changes of the parent module.

use vellum_card::{Governed, SpellCost};
use vellum_kernel::rule_changes::RuleKind;

use crate::table::GameTable;

/// Whether every rule in the game that changes what a spell costs by what it targets can only
/// raise the cost ([`super::target_raise`]), so an unpayable partial target choice cannot become
/// payable by choosing more targets.
#[cold]
#[inline(never)]
pub(crate) fn targets_only_raise(t: &GameTable) -> bool {
    t.rules_of(RuleKind::SpellCost).iter().all(|id| {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            return true;
        };
        !spells.reads_spell_targets() || matches!(change, SpellCost::More(_) | SpellCost::MoreBy(_))
    })
}
