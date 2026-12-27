// Generated from the card store by `just card header`: notes go below the end marker.
//! Nykthos, Shrine to Nyx
//! Legendary Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Choose a color. Add an amount of mana of that color equal to your devotion to that
//! color. (Your devotion to a color is the number of mana symbols of that color in the mana costs
//! of permanents you control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NykthosShrineToNyx
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            &[Term::devotion_to_chosen()],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
