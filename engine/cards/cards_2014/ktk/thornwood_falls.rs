// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornwood Falls
//! Land
//!
//! This land enters tapped.
//! When this land enters, you gain 1 life.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Phase draft eee993f3be3c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornwoodFalls
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();
