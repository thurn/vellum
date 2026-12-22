// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameborn Hellion {5}{R}
//! Creature — Hellion, 5/4
//!
//! Haste
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 498b120a1770: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamebornHellion
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
