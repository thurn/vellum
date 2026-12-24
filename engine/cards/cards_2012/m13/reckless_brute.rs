// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Brute {2}{R}
//! Creature — Ogre Warrior, 3/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 219d241c5da1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessBrute
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
