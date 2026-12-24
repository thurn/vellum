// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverpyre Verge
//! Land
//!
//! {T}: Add {R}.
//! {T}: Add {U}. Activate only if you control an Island or a Mountain.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverpyreVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Island),
            Filter::Subtype(Subtype::Mountain),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
