// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Mauler {R}
//! Creature — Dwarf Warrior, 2/1
//!
//! Equip abilities you activate that target this creature cost {2} less to activate.
// End of the generated card header.
// Provisional (unread 6e39dd7643b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenMauler
    .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
        Players::You,
        AbilityCost {
            sources: AbilitySources::Any,
            mana_abilities: false,
            less: 2,
            min_mana: 0,
            more: 0,
            only: CostedAbilities::Equip,
            targeting: Some(&Filter::OneOf(&Objects::This)),
        },
    ))])
    .card();
