// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron-Barb Hellion {5}{R}
//! Creature — Hellion Beast, 5/4
//!
//! Haste
//! This creature can't block.
// End of the generated card header.
// Phase draft d7f9278381a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronBarbHellion
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
