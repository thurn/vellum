// Generated from the card store by `just card header`: notes go below the end marker.
//! Daggerclaw Imp {2}{B}
//! Creature — Imp, 3/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Phase draft 599a6582de2a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaggerclawImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
