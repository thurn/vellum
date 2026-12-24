// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Bant {3}
//! Artifact
//!
//! {T}: Add {G}, {W}, or {U}.
// End of the generated card header.
// Provisional (unread 2bc109f59aed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfBant
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0011,
        amount: 1,
    })])
    .card();
