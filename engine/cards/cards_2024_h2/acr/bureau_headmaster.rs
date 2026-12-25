// Generated from the card store by `just card header`: notes go below the end marker.
//! Bureau Headmaster {R}{W}
//! Creature — Human Assassin, 2/2
//!
//! Equipment spells you cast cost {1} less to cast.
//! Equip abilities you activate cost {1} less to activate.
// End of the generated card header.
// Provisional (unread 84cc40f5d3be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BureauHeadmaster
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Equipment),
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: None,
            },
        )),
    ])
    .card();
