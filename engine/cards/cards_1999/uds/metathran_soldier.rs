// Generated from the card store by `just card header`: notes go below the end marker.
//! Metathran Soldier {1}{U}
//! Creature — Metathran Soldier, 1/1
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread e1c45866bafa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetathranSoldier
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
