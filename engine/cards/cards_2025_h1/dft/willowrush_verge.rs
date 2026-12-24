// Generated from the card store by `just card header`: notes go below the end marker.
//! Willowrush Verge
//! Land
//!
//! {T}: Add {U}.
//! {T}: Add {G}. Activate only if you control a Forest or an Island.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillowrushVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Island),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
