// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornithopter of Paradise {2}
//! Artifact Creature — Thopter, 0/2
//!
//! Flying
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 1f498165cc6d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrnithopterOfParadise
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
