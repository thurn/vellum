// Generated from the card store by `just card header`: notes go below the end marker.
//! Supreme Exemplar {6}{U}
//! Creature — Elemental, 10/10
//!
//! Flying
//! Champion an Elemental (When this enters, sacrifice it unless you exile another Elemental you
//! control. When this leaves the battlefield, that card returns to the battlefield.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupremeExemplar
    .keywords(Keywords::FLYING)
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
