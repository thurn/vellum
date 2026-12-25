// Generated from the card store by `just card header`: notes go below the end marker.
//! Training Grounds {U}
//! Enchantment
//!
//! Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce
//! the mana in that cost to less than one mana.
// End of the generated card header.
// Provisional (unread aa6ca42bbac5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrainingGrounds
    .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
        Players::EachPlayer,
        AbilityCost {
            sources: AbilitySources::Matching(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            mana_abilities: true,
            less: 2,
            min_mana: 1,
            more: 0,
            only: CostedAbilities::Any,
            targeting: None,
        },
    ))])
    .card();
