// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Drake {1}{U}{B}
//! Creature — Drake, 2/3
//!
//! Flying
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 1b0ea216e7ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
