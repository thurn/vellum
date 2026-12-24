// Generated from the card store by `just card header`: notes go below the end marker.
//! Geothermal Bog
//! Land — Swamp Mountain
//!
//! ({T}: Add {B} or {R}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft 42b8072c378e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeothermalBog
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
