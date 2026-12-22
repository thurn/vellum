// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Furnace
//! Artifact Land
//!
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft afe0d3c73bca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatFurnace
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();
