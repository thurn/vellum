// Generated from the card store by `just card header`: notes go below the end marker.
//! Blooming Marsh
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread 2bec86f8ca49, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloomingMarsh
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();
