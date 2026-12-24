// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple of Epiphany
//! Land
//!
//! This land enters tapped.
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread b607855a0e6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleOfEpiphany
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();
