// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Ruinous Blast {4}{W}
//! Legendary Sorcery
//!
//! (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
//! Exile all nonland permanents that aren't legendary.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasRuinousBlast
    .abilities(&[Ability::spell().effect(&exile(permanents(Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    ]))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
