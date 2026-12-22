// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreal Shelf
//! Snow Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Phase draft 4119946d271a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorealShelf
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();
