// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Jasper {0}
//! Legendary Artifact
//!
//! {T}: Add one mana of any color. Activate only if you control a Dragon.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxJasper
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))
        .if_you_control(&Filter::Subtype(Subtype::Dragon))])
    .card();
