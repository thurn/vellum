// Generated from the card store by `just card header`: notes go below the end marker.
//! Spotcycle Scouter {1}{W}
//! Artifact — Vehicle, 3/2
//!
//! When this Vehicle enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 213c9ce7dc70: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpotcycleScouter
    .abilities(&[when_enters(&scry(you(), 2)), Ability::crew(1)])
    .card();
