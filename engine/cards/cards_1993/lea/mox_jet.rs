// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Jet {0}
//! Artifact
//!
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft aab3f8bd936a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxJet
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
