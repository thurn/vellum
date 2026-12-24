// Generated from the card store by `just card header`: notes go below the end marker.
//! Long-Finned Skywhale {2}{U}{U}
//! Creature — Whale, 4/3
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread 9d04d7c97dca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongFinnedSkywhale
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();
