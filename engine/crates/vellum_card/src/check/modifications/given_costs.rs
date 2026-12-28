//! What an alternative cost that a rule change gives may be paid with.

use crate::continuous::{Governed, RuleChange, When};

/// Whether the parts of an alternative cost that `rule` gives, if it has any, are counters of the
/// caster, some of each, beside a cost of mana that may be {0}. Only a cost with parts may be paid
/// as though the spell had flash where it is paid at all.
pub(super) const fn pays_counters_alone(rule: &RuleChange) -> bool {
    let Governed::AlternativeCost { cost, parts, .. } = rule.what else {
        return true;
    };
    if parts.is_empty() {
        return cost.is_none() || !matches!(rule.when, When::AsInstant);
    }
    let mut i = 0;
    while i < parts.len() {
        if !matches!(parts[i], crate::CostPart::PayCounters(_, 1..)) {
            return false;
        }
        i += 1;
    }
    cost.is_some()
}
