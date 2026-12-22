// Generated from the card store by `just card header`: notes go below the end marker.
//! Spineless Thug {1}{B}
//! Creature — Phyrexian Zombie Mercenary, 2/2
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft 914b408ea807: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinelessThug
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
