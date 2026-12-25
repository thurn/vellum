// Generated from the card store by `just card header`: notes go below the end marker.
//! Copperline Gorge
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (unread e67ffb1c60f0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperlineGorge
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
