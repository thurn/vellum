//! Whether a cost has no mana, whether its parts and terms go with its mana, and whether a rule
//! change is one a definition may hold.

use super::{Checked, Malformed};
use crate::cost::{Chosen, CostPart, Measure};
use crate::{CastTerms, Cost, Face, ManaCost};

/// Whether a cost asks for no mana. [`crate::ManaCost::is_zero`] is not for a `const fn`.
pub(super) const fn no_mana(cost: &Cost) -> bool {
    let mana = &cost.mana;
    let mut symbols = 0;
    let mut i = 0;
    while i < mana.symbols.len() {
        symbols += mana.symbols[i] as u16;
        i += 1;
    }
    mana.generic == 0 && mana.x == 0 && symbols == 0 && mana.hybrid.is_empty()
}

/// Whether the cost a permission has its caster pay rather than the mana cost is generic mana
/// alone, and the cast has one such cost and is not free too ([`Malformed::CastInstead`]).
pub(super) const fn cast_terms(terms: &CastTerms) -> Checked {
    if terms.waterbends_mana_value && (terms.free || terms.instead.is_some()) {
        return Err(Malformed::CastInstead);
    }
    let Some(cost) = terms.instead else {
        return Ok(());
    };
    let colored = Cost::mana(ManaCost { generic: 0, ..cost });
    if terms.free || !no_mana(&colored) {
        return Err(Malformed::CastInstead);
    }
    Ok(())
}

/// Whether every part that pays for {X} ([`Measure::ForGenericX`]) stands beside a mana cost
/// with {X} ([`Malformed::GenericX`]).
pub(super) const fn generic_x(mana: ManaCost, parts: &[CostPart]) -> Checked {
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            CostPart::Chosen(
                _,
                Chosen {
                    measure: Measure::ForGenericX,
                    ..
                },
            ) if mana.x == 0 => return Err(Malformed::GenericX),
            CostPart::OneOf(costs) => {
                let mut j = 0;
                while j < costs.len() {
                    if let Err(malformed) = generic_x(costs[j].mana, costs[j].parts()) {
                        return Err(malformed);
                    }
                    j += 1;
                }
            }
            CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::Life(_)
            | CostPart::DiscardHand
            | CostPart::PayCounters(..)
            | CostPart::Mill(_)
            | CostPart::Materials(_) => {}
        }
        i += 1;
    }
    Ok(())
}

/// [`generic_x`] of the costs a face lists: its additional cost, beside its mana cost, and each
/// of its casting options that may tap for mana.
pub(super) const fn face_generic_x(face: &Face) -> Checked {
    let mut i = 0;
    while i < face.casting.len() {
        if let crate::CastingOption::Additional { cost, parts }
        | crate::CastingOption::Kicker { cost, parts, .. }
        | crate::CastingOption::Alternative { cost, parts, .. } = face.casting[i]
            && let Err(malformed) = generic_x(cost, parts)
        {
            return Err(malformed);
        }
        i += 1;
    }
    generic_x(face.cost, face.additional_cost)
}

/// Zone prohibitions need a source zone and a prohibition timing.
pub(super) const fn valid_rule(rule: Option<&crate::RuleChange>) -> bool {
    if let Some(rule) = rule
        && let crate::Governed::CastFromZone { zones, .. }
        | crate::Governed::EnterFromZone { from: zones, .. } = rule.what
    {
        matches!(rule.when, crate::When::Never)
            && !zones.is_empty()
            && crate::ZoneSet::ALL.includes(zones)
    } else if let Some(rule) = rule
        && let crate::Governed::KeyedCost { keyword, cost, .. } = rule.what
    {
        // A keyword that is a way to cast from a graveyard, or in a window of its own, is
        // found on the face that prints it, and no code asks for the X of a granted cost.
        matches!(rule.when, crate::When::AsUsual)
            && keyword.alternative()
            && keyword.window().is_none()
            && cost.x == 0
    } else {
        true
    }
}
