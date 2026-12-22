// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Drake {1}{U}{B}
//! Creature — Drake, 2/3
//!
//! Flying
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 1b0ea216e7ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
