// Generated from the card store by `just card header`: notes go below the end marker.
//! Hushwood Verge
//! Land
//!
//! {T}: Add {G}.
//! {T}: Add {W}. Activate only if you control a Forest or a Plains.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HushwoodVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Plains),
        ])),
    ])
    .card();
