// Generated from the card store by `just card header`: notes go below the end marker.
//! Plasma Elemental {5}{U}
//! Creature — Elemental, 4/1
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 491484efafe0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlasmaElemental
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
