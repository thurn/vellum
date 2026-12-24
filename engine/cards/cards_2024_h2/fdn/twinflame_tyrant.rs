// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinflame Tyrant {3}{R}{R}
//! Creature — Dragon, 3/5
//!
//! Flying
//! If a source you control would deal damage to an opponent or a permanent an opponent controls, it
//! deals double that damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinflameTyrant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&damage_times(
        &DamageMatch {
            source: Filter::Whose(&Players::You),
            to: Some(Recipients::Both(
                Players::EachOpponent,
                permanents(Filter::Whose(&Players::EachOpponent)),
            )),
            combat: None,
        },
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
