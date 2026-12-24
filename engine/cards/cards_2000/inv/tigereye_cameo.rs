// Generated from the card store by `just card header`: notes go below the end marker.
//! Tigereye Cameo {3}
//! Artifact
//!
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (unread 1a8e5964823a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TigereyeCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0001,
        amount: 1,
    })])
    .card();
