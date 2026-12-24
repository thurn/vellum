// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Quarry
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread e0cfaec858dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneQuarry
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();
