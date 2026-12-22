// Generated from the card store by `just card header`: notes go below the end marker.
//! Metathran Soldier {1}{U}
//! Creature — Metathran Soldier, 1/1
//!
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft e1c45866bafa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetathranSoldier
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
