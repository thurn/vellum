// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashenmoor Gouger {B/R}{B/R}{B/R}
//! Creature — Elemental Warrior, 4/4
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft 2c19957e08a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshenmoorGouger
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
