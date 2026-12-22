// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Sapphire {0}
//! Artifact
//!
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft 275782877252: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxSapphire
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])
    .card();
