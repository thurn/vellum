// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinkdrinker Daredevil {2}{R}
//! Creature — Goblin Rogue, 1/3
//!
//! Giant spells you cast cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 221614d8af5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StinkdrinkerDaredevil
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Giant),
        SpellCost::Less(2),
    ))])
    .card();
