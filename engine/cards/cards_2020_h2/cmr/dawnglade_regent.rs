// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnglade Regent {5}{G}{G}
//! Creature — Elk, 8/8
//!
//! When this creature enters, you become the monarch.
//! As long as you're the monarch, permanents you control have hexproof.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawngladeRegent
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Whose(&Players::You)),
            condition: Some(Condition::Holds(Players::You, PlayerDesignation::Monarch)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
