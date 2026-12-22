// Generated from the card store by `just card header`: notes go below the end marker.
//! Utvara Scalper {1}{R}
//! Creature — Goblin Scout, 1/2
//!
//! Flying
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 0c0817d4eded: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtvaraScalper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
