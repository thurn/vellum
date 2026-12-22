// Generated from the card store by `just card header`: notes go below the end marker.
//! Azusa, Lost but Seeking {2}{G}
//! Legendary Creature — Human Monk, 1/2
//!
//! You may play two additional lands on each of your turns.
// End of the generated card header.
// Phase draft 7b4ba8220065: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzusaLostButSeeking
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::ExtraLandPlays(2),
        when: When::AsUsual,
    })])
    .card();
