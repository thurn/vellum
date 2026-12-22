// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulldrifter {3}{U}{U}
//! Artifact — Vehicle, 3/2
//!
//! Flying
//! When this Vehicle enters, draw two cards.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 1ba9d11add39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hulldrifter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 2)), Ability::crew(3)])
    .card();
