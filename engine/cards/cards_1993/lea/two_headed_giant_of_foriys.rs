// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Giant of Foriys {4}{R}
//! Creature — Giant, 4/4
//!
//! Trample
//! This creature can block an additional creature each combat.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwoHeadedGiantOfForiys
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAdditional(this(), 1),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
