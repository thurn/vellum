// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornspire Verge
//! Land
//!
//! {T}: Add {R}.
//! {T}: Add {G}. Activate only if you control a Mountain or a Forest.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornspireVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Mountain),
            Filter::Subtype(Subtype::Forest),
        ])),
    ])
    .card();
