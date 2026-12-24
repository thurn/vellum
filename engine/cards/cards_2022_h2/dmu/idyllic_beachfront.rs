// Generated from the card store by `just card header`: notes go below the end marker.
//! Idyllic Beachfront
//! Land — Plains Island
//!
//! ({T}: Add {W} or {U}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft e1503b84ef58: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdyllicBeachfront
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
