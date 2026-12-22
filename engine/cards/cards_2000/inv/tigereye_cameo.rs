// Generated from the card store by `just card header`: notes go below the end marker.
//! Tigereye Cameo {3}
//! Artifact
//!
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Phase draft 1a8e5964823a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TigereyeCameo
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0001,
        amount: 1,
    })])
    .card();
