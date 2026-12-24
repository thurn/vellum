// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoverguard Observer {2}{U}{U}
//! Creature — Drone, 3/3
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread c1b1f43174a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoverguardObserver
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
