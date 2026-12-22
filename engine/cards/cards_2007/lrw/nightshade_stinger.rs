// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightshade Stinger {B}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Phase draft 0b66a49e9935: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightshadeStinger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
