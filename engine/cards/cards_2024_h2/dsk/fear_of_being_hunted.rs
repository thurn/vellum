// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Being Hunted {1}{R}{R}
//! Enchantment Creature — Nightmare, 4/2
//!
//! Haste
//! This creature must be blocked if able.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfBeingHunted
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
