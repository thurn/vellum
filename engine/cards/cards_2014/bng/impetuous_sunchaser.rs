// Generated from the card store by `just card header`: notes go below the end marker.
//! Impetuous Sunchaser {1}{R}
//! Creature — Human Soldier, 1/1
//!
//! Flying, haste
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread d87d40941cc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpetuousSunchaser
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
