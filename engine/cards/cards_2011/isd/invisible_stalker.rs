// Generated from the card store by `just card header`: notes go below the end marker.
//! Invisible Stalker {1}{U}
//! Creature — Human Rogue, 1/1
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft b55211573031: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvisibleStalker
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
