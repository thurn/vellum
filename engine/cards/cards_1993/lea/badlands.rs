// Generated from the card store by `just card header`: notes go below the end marker.
//! Badlands
//! Land — Swamp Mountain
//!
//! ({T}: Add {B} or {R}.)
// End of the generated card header.
// Phase draft d40ce88be8d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Badlands
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();
