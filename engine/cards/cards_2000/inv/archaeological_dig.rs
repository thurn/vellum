// Generated from the card store by `just card header`: notes go below the end marker.
//! Archaeological Dig
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Add one mana of any color.
// End of the generated card header.
// Provisional (unread d69e05efd69b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchaeologicalDig
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
    ])
    .card();
