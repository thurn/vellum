// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderwine Hub
//! Land
//!
//! As this land enters, you may reveal a Merfolk card from your hand. If you don't, this land
//! enters tapped.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderwineHub
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&Filter::Subtype(
            Subtype::Merfolk,
        ))),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
