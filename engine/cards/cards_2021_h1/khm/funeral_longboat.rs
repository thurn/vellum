// Generated from the card store by `just card header`: notes go below the end marker.
//! Funeral Longboat {2}
//! Artifact — Vehicle, 3/3
//!
//! Vigilance
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 18e887ab28d7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuneralLongboat
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::crew(1)])
    .card();
