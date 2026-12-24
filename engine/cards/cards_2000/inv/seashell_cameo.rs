// Generated from the card store by `just card header`: notes go below the end marker.
//! Seashell Cameo {3}
//! Artifact
//!
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (unread 1754bbecb08e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeashellCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_0011,
        amount: 1,
    })])
    .card();
