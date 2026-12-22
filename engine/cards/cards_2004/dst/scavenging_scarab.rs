// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenging Scarab {3}{B}
//! Creature — Insect, 3/3
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft 05bf6c2bc374: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengingScarab
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
