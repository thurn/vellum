// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishadan Airship {2}{U}
//! Creature — Human Pirate, 3/1
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread 3f5087ad62ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishadanAirship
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
