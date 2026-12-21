// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinkdrinker Daredevil {2}{R}
//! Creature — Goblin Rogue, 1/3
//!
//! Giant spells you cast cost {2} less to cast.
// End of the generated card header.
// Phase draft 221614d8af5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StinkdrinkerDaredevil
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Giant),
        SpellCost::Less(2),
    ))])
    .card();
