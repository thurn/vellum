// Generated from the card store by `just card header`: notes go below the end marker.
//! Ribskiff {4}
//! Artifact — Vehicle, 4/4
//!
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
//! When this Vehicle enters, draw a card.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 78f346a015a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ribskiff
    .abilities(&[
        Ability::toxic(2),
        when_enters(&draw(you(), 1)),
        Ability::crew(3),
    ])
    .card();
