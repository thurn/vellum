// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulcan
//! Land — Planet
//!
//! This land enters tapped.
//! When this land enters, you gain 1 life.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Phase draft 0ca2d858d4b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vulcan
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();
