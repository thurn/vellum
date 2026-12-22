// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Brute {2}{R}
//! Creature — Ogre Warrior, 3/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 219d241c5da1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessBrute
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
