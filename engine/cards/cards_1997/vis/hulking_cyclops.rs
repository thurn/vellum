// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulking Cyclops {3}{R}{R}
//! Creature — Cyclops, 5/5
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft 54c6ad57e1ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulkingCyclops
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
