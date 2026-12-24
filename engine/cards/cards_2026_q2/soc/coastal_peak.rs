// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Peak
//! Land — Island Mountain
//!
//! ({T}: Add {U} or {R}.)
//! This land enters tapped.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft b47c200226aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalPeak
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cycling(mana("{2}")),
    ])
    .card();
