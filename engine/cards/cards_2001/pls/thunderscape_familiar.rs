// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderscape Familiar {1}{R}
//! Creature — Kavu, 1/1
//!
//! First strike
//! Black spells and green spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread a1728f2406f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderscapeFamiliar
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::GREEN)]),
        SpellCost::Less(1),
    ))])
    .card();
