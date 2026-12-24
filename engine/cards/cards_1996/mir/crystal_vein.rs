// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Vein
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Add {C}{C}.
// End of the generated card header.
// Provisional (unread d2bac3e6d22f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalVein
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::Colorless, 2)),
    ])
    .card();
