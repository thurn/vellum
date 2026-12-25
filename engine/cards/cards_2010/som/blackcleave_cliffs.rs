// Generated from the card store by `just card header`: notes go below the end marker.
//! Blackcleave Cliffs
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread 01a7ba6c3e72, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackcleaveCliffs
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();
