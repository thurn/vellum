// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonfly Suit {2}{W}
//! Artifact — Vehicle, 3/2
//!
//! Flying
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 5f4d1ed35bb5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonflySuit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::crew(1)])
    .card();
