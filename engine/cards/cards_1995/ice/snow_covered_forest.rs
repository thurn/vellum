// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Forest
//! Basic Snow Land — Forest
//!
//! ({T}: Add {G}.)
// End of the generated card header.
// Phase draft 260c264bd9d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredForest
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
