// Generated from the card store by `just card header`: notes go below the end marker.
//! Tresserhorn Sinks
//! Snow Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread beb6e185e52c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TresserhornSinks
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();
