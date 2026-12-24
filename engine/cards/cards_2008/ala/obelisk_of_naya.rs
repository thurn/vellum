// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Naya {3}
//! Artifact
//!
//! {T}: Add {R}, {G}, or {W}.
// End of the generated card header.
// Provisional (unread acc9d3895ad0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfNaya
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_1001,
        amount: 1,
    })])
    .card();
