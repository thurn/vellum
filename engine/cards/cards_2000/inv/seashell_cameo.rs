// Generated from the card store by `just card header`: notes go below the end marker.
//! Seashell Cameo {3}
//! Artifact
//!
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Phase draft 1754bbecb08e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeashellCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_0011,
        amount: 1,
    })])
    .card();
