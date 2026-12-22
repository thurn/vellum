// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Legion Dreadnought {5}
//! Artifact — Vehicle, 4/6
//!
//! Vigilance
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 3ed1b8f20f09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskLegionDreadnought
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::crew(2)])
    .card();
