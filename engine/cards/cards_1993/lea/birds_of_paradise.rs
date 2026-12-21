// Generated from the card store by `just card header`: notes go below the end marker.
//! Birds of Paradise {G}
//! Creature — Bird, 0/1
//!
//! Flying
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 430a7e55b0a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BirdsOfParadise
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
