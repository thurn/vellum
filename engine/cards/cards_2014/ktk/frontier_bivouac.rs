// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Bivouac
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}, {U}, or {R}.
// End of the generated card header.
// Phase draft a93353b34e6b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontierBivouac
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1010,
            amount: 1,
        }),
    ])
    .card();
