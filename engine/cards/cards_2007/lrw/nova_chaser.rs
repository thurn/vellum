// Generated from the card store by `just card header`: notes go below the end marker.
//! Nova Chaser {3}{R}
//! Creature — Elemental Warrior, 10/2
//!
//! Trample
//! Champion an Elemental (When this enters, sacrifice it unless you exile another Elemental you
//! control. When this leaves the battlefield, that card returns to the battlefield.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovaChaser
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::Subtype(Subtype::Elemental),
        })),
        Ability::champion_return(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
