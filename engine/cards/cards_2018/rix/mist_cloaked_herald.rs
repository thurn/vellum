// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist-Cloaked Herald {U}
//! Creature — Merfolk Warrior, 1/1
//!
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft 9d2f02b1fa53: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistCloakedHerald
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
