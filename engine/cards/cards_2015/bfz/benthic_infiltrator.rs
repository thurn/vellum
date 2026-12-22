// Generated from the card store by `just card header`: notes go below the end marker.
//! Benthic Infiltrator {2}{U}
//! Creature — Eldrazi Drone, 1/4
//!
//! Devoid (This card has no color.)
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft 9b1da476e41e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenthicInfiltrator
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::INGEST,
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
