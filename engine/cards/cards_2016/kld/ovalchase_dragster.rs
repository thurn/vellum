// Generated from the card store by `just card header`: notes go below the end marker.
//! Ovalchase Dragster {4}
//! Artifact — Vehicle, 6/1
//!
//! Trample, haste
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 10277c828a61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvalchaseDragster
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::crew(1)])
    .card();
