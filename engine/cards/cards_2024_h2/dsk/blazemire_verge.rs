// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazemire Verge
//! Land
//!
//! {T}: Add {B}.
//! {T}: Add {R}. Activate only if you control a Swamp or a Mountain.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazemireVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).if_you_control(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Mountain),
        ])),
    ])
    .card();
