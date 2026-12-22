// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Fleet Sprinter {1}{U}{R}
//! Creature — Human Pirate, 2/2
//!
//! Haste
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft 697a4feabcad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFleetSprinter
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
