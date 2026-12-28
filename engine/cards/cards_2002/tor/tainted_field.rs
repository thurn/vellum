// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Field
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {W} or {B}. Activate only if you control a Swamp.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedField
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        })
        .if_you_control(&Filter::Subtype(Subtype::Swamp)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
