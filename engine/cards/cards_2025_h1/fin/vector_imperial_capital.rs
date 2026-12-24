// Generated from the card store by `just card header`: notes go below the end marker.
//! Vector, Imperial Capital
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread e0fe8fa50d4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VectorImperialCapital
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();
