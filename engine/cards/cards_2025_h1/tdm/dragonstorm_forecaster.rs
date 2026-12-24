// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonstorm Forecaster {U}
//! Creature — Human Scout, 0/3
//!
//! {2}, {T}: Search your library for a card named Dragonstorm Globe or Boulderborn Dragon, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonstormForecaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Named("Dragonstorm Globe"),
                Filter::Named("Boulderborn Dragon"),
            ]),
            Found::RevealToHand,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
