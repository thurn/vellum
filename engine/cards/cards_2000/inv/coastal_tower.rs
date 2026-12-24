// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Tower
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (unread 3d131311d74a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalTower
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();
