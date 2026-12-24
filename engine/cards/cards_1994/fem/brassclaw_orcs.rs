// Generated from the card store by `just card header`: notes go below the end marker.
//! Brassclaw Orcs {2}{R}
//! Creature — Orc, 3/2
//!
//! This creature can't block creatures with power 2 or greater.
// End of the generated card header.
// Provisional (unread 42f3d10463ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrassclawOrcs
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Not(&power_at_least(2)),
        },
        when: When::AsUsual,
    })])
    .card();
