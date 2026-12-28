// Generated from the card store by `just card header`: notes go below the end marker.
//! Suppression Field {1}{W}
//! Enchantment
//!
//! Activated abilities cost {2} more to activate unless they're mana abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuppressionField
    .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
        Players::EachPlayer,
        AbilityCost {
            sources: AbilitySources::Any,
            mana_abilities: false,
            less: 0,
            min_mana: 0,
            more: 2,
            only: CostedAbilities::Any,
            targeting: None,
        },
    ))])
    .card();
