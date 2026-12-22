// Generated from the card store by `just card header`: notes go below the end marker.
//! Troll-Horn Cameo {3}
//! Artifact
//!
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Phase draft 7fd04d8eef47: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrollHornCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_1000,
        amount: 1,
    })])
    .card();
