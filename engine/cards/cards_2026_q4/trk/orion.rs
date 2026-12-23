// Generated from the card store by `just card header`: notes go below the end marker.
//! Orion
//! Land — Planet
//!
//! This land enters tapped.
//! When this land enters, you gain 1 life.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Phase draft 442aa66ecc71: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Orion
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
