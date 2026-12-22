// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Skiff {2}
//! Artifact — Vehicle, 2/3
//!
//! Flying
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 968578221b80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkySkiff
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::crew(1)])
    .card();
