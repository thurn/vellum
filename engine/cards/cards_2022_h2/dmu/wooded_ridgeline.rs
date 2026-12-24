// Generated from the card store by `just card header`: notes go below the end marker.
//! Wooded Ridgeline
//! Land — Mountain Forest
//!
//! ({T}: Add {R} or {G}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 202f121ff77d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodedRidgeline
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
