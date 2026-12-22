// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple of Triumph
//! Land
//!
//! This land enters tapped.
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Phase draft 436fdaf83511: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleOfTriumph
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();
