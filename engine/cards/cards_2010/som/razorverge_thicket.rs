// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorverge Thicket
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (unread 199e68f10f06, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorvergeThicket
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();
