// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Agent {1}{U}
//! Creature — Phyrexian Human Rogue, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft a2c275de0d41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedAgent
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
