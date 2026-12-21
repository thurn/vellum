// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashen Monstrosity {5}{R}{R}
//! Creature — Spirit, 7/4
//!
//! Haste
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft c18eea9b816b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshenMonstrosity
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
