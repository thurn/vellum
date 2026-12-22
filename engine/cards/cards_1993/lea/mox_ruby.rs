// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Ruby {0}
//! Artifact
//!
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft 895e853dc31d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxRuby
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();
