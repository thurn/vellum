// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironclaw Orcs {1}{R}
//! Creature — Orc, 2/2
//!
//! This creature can't block creatures with power 2 or greater.
// End of the generated card header.
// Provisional (unread 547f944ac4bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronclawOrcs
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Not(&power_at_least(2)),
        },
        when: When::AsUsual,
    })])
    .card();
