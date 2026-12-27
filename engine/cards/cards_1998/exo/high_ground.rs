// Generated from the card store by `just card header`: notes go below the end marker.
//! High Ground {W}
//! Enchantment
//!
//! Each creature you control can block an additional creature each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighGround
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAdditional(permanents(creature_you_control()), 1),
        when: When::AsUsual,
    })])
    .card();
