// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Cutthroat {1}{B}
//! Creature — Rat Warrior, 2/1
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! This creature can't block.
// End of the generated card header.
// Phase draft ce64f6b7a47d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NezumiCutthroat
    .keywords(Keywords::FEAR)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
