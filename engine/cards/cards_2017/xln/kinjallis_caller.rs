// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinjalli's Caller {W}
//! Creature — Human Cleric, 0/3
//!
//! Dinosaur spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft 991d2dd8b4d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinjallisCaller
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Dinosaur),
        SpellCost::Less(1),
    ))])
    .card();
