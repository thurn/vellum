// Generated from the card store by `just card header`: notes go below the end marker.
//! Aradara Express {5}
//! Artifact — Vehicle, 8/6
//!
//! Menace
//! Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 4616ded7261f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AradaraExpress
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::crew(4)])
    .card();
