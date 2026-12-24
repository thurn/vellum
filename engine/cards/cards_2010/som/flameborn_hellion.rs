// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameborn Hellion {5}{R}
//! Creature — Hellion, 5/4
//!
//! Haste
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 498b120a1770, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamebornHellion
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
