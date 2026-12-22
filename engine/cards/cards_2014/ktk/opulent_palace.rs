// Generated from the card store by `just card header`: notes go below the end marker.
//! Opulent Palace
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}, {G}, or {U}.
// End of the generated card header.
// Phase draft 827163c6d60c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpulentPalace
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0110,
            amount: 1,
        }),
    ])
    .card();
