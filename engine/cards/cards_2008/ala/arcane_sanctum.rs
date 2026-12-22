// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Sanctum
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}, {U}, or {B}.
// End of the generated card header.
// Phase draft 15c6400742c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneSanctum
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0111,
            amount: 1,
        }),
    ])
    .card();
