// Generated from the card store by `just card header`: notes go below the end marker.
//! Seaside Citadel
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}, {W}, or {U}.
// End of the generated card header.
// Phase draft c3d68ce9e5e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasideCitadel
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0011,
            amount: 1,
        }),
    ])
    .card();
