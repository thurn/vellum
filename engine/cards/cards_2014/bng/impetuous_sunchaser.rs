// Generated from the card store by `just card header`: notes go below the end marker.
//! Impetuous Sunchaser {1}{R}
//! Creature — Human Soldier, 1/1
//!
//! Flying, haste
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft d87d40941cc8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpetuousSunchaser
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
