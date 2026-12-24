// Generated from the card store by `just card header`: notes go below the end marker.
//! Arctic Treeline
//! Snow Land — Forest Plains
//!
//! ({T}: Add {G} or {W}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft 346de666ad95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcticTreeline
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
