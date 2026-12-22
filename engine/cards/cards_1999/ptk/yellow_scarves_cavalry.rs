// Generated from the card store by `just card header`: notes go below the end marker.
//! Yellow Scarves Cavalry {1}{R}
//! Creature — Human Soldier, 1/1
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! This creature can't block.
// End of the generated card header.
// Phase draft 4306803987d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YellowScarvesCavalry
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
