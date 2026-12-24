// Generated from the card store by `just card header`: notes go below the end marker.
//! Highland Forest
//! Snow Land — Mountain Forest
//!
//! ({T}: Add {R} or {G}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft c9f898631b96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighlandForest
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
