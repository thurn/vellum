// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of Geometries {4}
//! Creature — Eldrazi Drone, 2/3
//!
//! Vigilance
//! {T}: Add {C}. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 0825be8fb8ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfGeometries
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
