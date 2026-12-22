// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken Sanctuary
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Phase draft 776228e92c8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenSanctuary
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
    ])
    .card();
