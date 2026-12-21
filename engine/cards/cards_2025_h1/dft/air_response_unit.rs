// Generated from the card store by `just card header`: notes go below the end marker.
//! Air Response Unit {2}{W}
//! Artifact — Vehicle, 3/3
//!
//! Flying, vigilance
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft c5e5f3b0b8ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirResponseUnit
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::crew(1)])
    .card();
