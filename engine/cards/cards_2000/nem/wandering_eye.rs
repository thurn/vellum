// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Eye {2}{U}
//! Creature — Illusion, 1/3
//!
//! Flying
//! Players play with their hands revealed.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderingEye
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(PlayerRules::HAND_REVEALED),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
