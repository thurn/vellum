// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaker of Armies {8}
//! Creature — Eldrazi, 10/8
//!
//! All creatures able to block this creature do so.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakerOfArmies
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBlock(Objects::This),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
