// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple of Plenty
//! Land
//!
//! This land enters tapped.
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Phase draft 6854d27111e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleOfPlenty
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();
