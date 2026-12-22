// Generated from the card store by `just card header`: notes go below the end marker.
//! Irontread Crusher {4}
//! Artifact — Vehicle, 6/6
//!
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 8b5a86a08653: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrontreadCrusher
    .abilities(&[Ability::crew(3)])
    .card();
