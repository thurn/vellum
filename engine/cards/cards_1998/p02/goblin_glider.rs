// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Glider {1}{R}
//! Creature — Goblin, 1/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Phase draft f56c5e8d83bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
