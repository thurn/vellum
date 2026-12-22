// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Raider {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft 32a59c64ce75: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRaider
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
