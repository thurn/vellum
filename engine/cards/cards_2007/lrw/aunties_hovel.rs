// Generated from the card store by `just card header`: notes go below the end marker.
//! Auntie's Hovel
//! Land
//!
//! As this land enters, you may reveal a Goblin card from your hand. If you don't, this land enters
//! tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuntiesHovel
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&Filter::Subtype(
            Subtype::Goblin,
        ))),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
