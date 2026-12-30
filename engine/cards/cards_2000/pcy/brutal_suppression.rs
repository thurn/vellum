// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutal Suppression {R}
//! Enchantment
//!
//! Activated abilities of nontoken Rebels cost an additional "Sacrifice a land" to activate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Nontoken Rebels."
const REBELS: Filter = Filter::All(&[Filter::Not(&Filter::Token), Filter::Subtype(Subtype::Rebel)]);

pub static CARD: CardDef = Printed::BrutalSuppression
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange::ability_costs_also(
                AbilityCost::of(AbilitySources::Matching(REBELS)),
                &const { CostPart::sacrifice(Filter::Types(Types::LAND)) },
            )
        },
    )])
    .card();
