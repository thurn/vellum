// Generated from the card store by `just card header`: notes go below the end marker.
//! Utvara Scalper {1}{R}
//! Creature — Goblin Scout, 1/2
//!
//! Flying
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 0c0817d4eded, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtvaraScalper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
