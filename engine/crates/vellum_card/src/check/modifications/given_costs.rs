//! What an alternative cost that a rule change gives may be paid with.

use crate::continuous::{Governed, RuleChange, When};
use crate::{Chosen, CostAction, CostPart, Filter, ManaCost, Measure, Zone};

/// Whether the engine can pay the parts of an alternative cost that `rule` gives, if it has any.
/// They are counters of the caster, some of each, beside a cost of mana that may be {0}. Or they
/// are the discard of one card that shares a color with the spell, with no mana and the spell's own
/// timing. Only a cost with parts may be paid as though the spell had flash where it is paid at all.
pub(super) const fn pays_supported_parts(rule: &RuleChange) -> bool {
    let Governed::AlternativeCost { cost, parts, .. } = rule.what else {
        return true;
    };
    if parts.is_empty() {
        return cost.is_none() || !matches!(rule.when, When::AsInstant);
    }
    if let [
        CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::SharesColorWithThis,
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ] = parts
    {
        return matches!(cost, Some(ManaCost::NONE)) && matches!(rule.when, When::AsUsual);
    }
    let mut i = 0;
    while i < parts.len() {
        if !matches!(parts[i], CostPart::PayCounters(_, 1..)) {
            return false;
        }
        i += 1;
    }
    cost.is_some()
}
