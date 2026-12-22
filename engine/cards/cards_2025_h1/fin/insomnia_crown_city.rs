// Generated from the card store by `just card header`: notes go below the end marker.
//! Insomnia, Crown City
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Phase draft 751cc0d4cfe2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsomniaCrownCity
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
    ])
    .card();
