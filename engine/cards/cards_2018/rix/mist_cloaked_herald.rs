// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist-Cloaked Herald {U}
//! Creature — Merfolk Warrior, 1/1
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 9d2f02b1fa53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistCloakedHerald
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
