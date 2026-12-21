// Generated from the card store by `just card header`: notes go below the end marker.
//! Sterling Hound {3}
//! Artifact Creature — Dog, 3/2
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Phase draft a410fadc9246: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SterlingHound
    .abilities(&[when_enters(&surveil(you(), 2))])
    .card();
