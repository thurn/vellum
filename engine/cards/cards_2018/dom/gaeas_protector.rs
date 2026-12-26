// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Protector {3}{G}
//! Creature — Elemental Warrior, 4/2
//!
//! This creature must be blocked if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasProtector
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
