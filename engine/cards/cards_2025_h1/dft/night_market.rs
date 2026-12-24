// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Market
//! Land
//!
//! This land enters tapped. As it enters, choose a color.
//! {T}: Add one mana of the chosen color.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightMarket
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
        Ability::cycling(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
