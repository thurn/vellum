// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloomlake Verge
//! Land
//!
//! {T}: Add {U}.
//! {T}: Add {B}. Activate only if you control an Island or a Swamp.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloomlakeVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Island),
            Filter::Subtype(Subtype::Swamp),
        ])),
    ])
    .card();
