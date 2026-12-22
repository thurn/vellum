// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault of Whispers
//! Artifact Land
//!
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft 8bb78b37b552: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaultOfWhispers
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
