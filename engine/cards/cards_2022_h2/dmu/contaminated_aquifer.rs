// Generated from the card store by `just card header`: notes go below the end marker.
//! Contaminated Aquifer
//! Land — Island Swamp
//!
//! ({T}: Add {U} or {B}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft 9b24ebab5576: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContaminatedAquifer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
