// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Dasher {1}{R}
//! Creature — Human Berserker, 2/2
//!
//! Haste
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 4f9d41e63dcf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValleyDasher
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
