// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallant Citizen {G/W}{G/W}
//! Creature — Human Citizen, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 805c06f2ae64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallantCitizen
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
