// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunbillow Verge
//! Land
//!
//! {T}: Add {W}.
//! {T}: Add {R}. Activate only if you control a Mountain or a Plains.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunbillowVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Mountain),
            Filter::Subtype(Subtype::Plains),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
