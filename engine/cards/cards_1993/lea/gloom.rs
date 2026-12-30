// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloom {2}{B}
//! Enchantment
//!
//! White spells cost {3} more to cast.
//! Activated abilities of white enchantments cost {3} more to activate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gloom
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Colors(Colors::WHITE),
            SpellCost::More(3),
        )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Colors(Colors::WHITE),
                ])),
                mana_abilities: true,
                less: 0,
                min_mana: 0,
                more: 3,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
