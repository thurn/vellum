// Generated from the card store by `just card header`: notes go below the end marker.
//! Swiftwater Cliffs
//! Land
//!
//! This land enters tapped.
//! When this land enters, you gain 1 life.
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread e4eba8e88169, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftwaterCliffs
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();
