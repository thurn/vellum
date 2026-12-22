// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Pearl {0}
//! Artifact
//!
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 12782d6aeec6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxPearl
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();
