// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Vantage
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread aad18a8304d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringVantage
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();
