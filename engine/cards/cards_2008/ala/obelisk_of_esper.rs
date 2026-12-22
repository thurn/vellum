// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Esper {3}
//! Artifact
//!
//! {T}: Add {W}, {U}, or {B}.
// End of the generated card header.
// Phase draft 1878d5443106: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfEsper
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_0111,
        amount: 1,
    })])
    .card();
