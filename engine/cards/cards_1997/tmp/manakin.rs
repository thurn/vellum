// Generated from the card store by `just card header`: notes go below the end marker.
//! Manakin {2}
//! Artifact Creature — Construct, 1/1
//!
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 0e281ff84c3c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manakin
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
