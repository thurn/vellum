// Generated from the card store by `just card header`: notes go below the end marker.
//! Baron, Airship Kingdom
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Phase draft e966f4fa74cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaronAirshipKingdom
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();
