// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Volcano
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread a286e51c1bf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgVolcano
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();
