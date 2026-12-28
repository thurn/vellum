// Generated from the card store by `just card header`: notes go below the end marker.
//! Turbulent Fen
//! Land — Swamp Forest
//!
//! ({T}: Add {B} or {G}.)
//! This land enters tapped unless your opponents control eight or more lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNDER_EIGHT: Condition = Condition::Not(&Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        land(),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(8),
));

pub static CARD: CardDef = Printed::TurbulentFen
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&UNDER_EIGHT),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
