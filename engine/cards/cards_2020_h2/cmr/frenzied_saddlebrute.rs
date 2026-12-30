// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Saddlebrute {4}{R}
//! Creature — Orc Warrior, 5/4
//!
//! Haste
//! All creatures can attack your opponents and planeswalkers your opponents control as though those
//! creatures had haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedSaddlebrute
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&attack_as_though_hasty(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        },
        Some(Players::EachOpponent),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
