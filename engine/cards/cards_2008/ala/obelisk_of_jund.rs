// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Jund {3}
//! Artifact
//!
//! {T}: Add {B}, {R}, or {G}.
// End of the generated card header.
// Phase draft 4b8d3153f470: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfJund
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_1100,
        amount: 1,
    })])
    .card();
