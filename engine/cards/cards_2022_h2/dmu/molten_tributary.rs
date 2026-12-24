// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Tributary
//! Land — Island Mountain
//!
//! ({T}: Add {U} or {R}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft e56a5ff04bfd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenTributary
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
