// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Emerald {0}
//! Artifact
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft e57f64f650e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxEmerald
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
