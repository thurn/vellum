// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartstone {3}
//! Artifact
//!
//! Activated abilities of creatures cost {1} less to activate. This effect can't reduce the mana in
//! that cost to less than one mana.
// End of the generated card header.
// Provisional (unread 5ddb52d1ec48, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Heartstone
    .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
        Players::EachPlayer,
        AbilityCost {
            sources: AbilitySources::Matching(Filter::Types(Types::CREATURE)),
            mana_abilities: true,
            less: 1,
            min_mana: 1,
            more: 0,
            only: CostedAbilities::Any,
            targeting: None,
        },
    ))])
    .card();
