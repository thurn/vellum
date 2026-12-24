// Generated from the card store by `just card header`: notes go below the end marker.
//! Bleachbone Verge
//! Land
//!
//! {T}: Add {B}.
//! {T}: Add {W}. Activate only if you control a Plains or a Swamp.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BleachboneVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Subtype(Subtype::Swamp),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
