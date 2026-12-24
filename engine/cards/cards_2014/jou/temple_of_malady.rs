// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple of Malady
//! Land
//!
//! This land enters tapped.
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread 6d8787bae358, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleOfMalady
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();
