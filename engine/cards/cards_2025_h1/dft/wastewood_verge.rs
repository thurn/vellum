// Generated from the card store by `just card header`: notes go below the end marker.
//! Wastewood Verge
//! Land
//!
//! {T}: Add {G}.
//! {T}: Add {B}. Activate only if you control a Swamp or a Forest.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WastewoodVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Forest),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
