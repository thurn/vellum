// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of Geometries {4}
//! Creature — Eldrazi Drone, 2/3
//!
//! Vigilance
//! {T}: Add {C}. ({C} represents colorless mana.)
// End of the generated card header.
// Phase draft 0825be8fb8ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfGeometries
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
