// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Interloper {1}{B}
//! Creature — Vampire Scout, 2/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Phase draft 15f49936d5b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireInterloper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
