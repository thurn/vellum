// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Brigand {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 57ffacf7f269: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBrigand
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
