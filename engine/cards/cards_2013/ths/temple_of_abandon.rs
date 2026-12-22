// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple of Abandon
//! Land
//!
//! This land enters tapped.
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Phase draft ba45a51ee570: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleOfAbandon
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
