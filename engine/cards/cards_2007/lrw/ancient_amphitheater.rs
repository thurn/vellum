// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Amphitheater
//! Land
//!
//! As this land enters, you may reveal a Giant card from your hand. If you don't, this land enters
//! tapped.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientAmphitheater
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&Filter::Subtype(
            Subtype::Giant,
        ))),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
