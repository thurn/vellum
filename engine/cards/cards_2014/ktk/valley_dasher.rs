// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Dasher {1}{R}
//! Creature — Human Berserker, 2/2
//!
//! Haste
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 4f9d41e63dcf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValleyDasher
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
