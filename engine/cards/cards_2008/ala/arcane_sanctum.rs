// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Sanctum
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}, {U}, or {B}.
// End of the generated card header.
// Provisional (unread 15c6400742c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneSanctum
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0111,
            amount: 1,
        }),
    ])
    .card();
