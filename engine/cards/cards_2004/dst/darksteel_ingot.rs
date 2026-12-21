// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Ingot {3}
//! Artifact
//!
//! Indestructible (Effects that say "destroy" don't destroy this artifact.)
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 51bad9a3c21a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelIngot
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
