// Generated from the card store by `just card header`: notes go below the end marker.
//! Troll-Horn Cameo {3}
//! Artifact
//!
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (unread 7fd04d8eef47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrollHornCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_1000,
        amount: 1,
    })])
    .card();
