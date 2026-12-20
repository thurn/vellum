// Generated from the card store by `just card header`: notes go below the end marker.
//! Council of Advisors {2}{U}
//! Creature — Human Advisor, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 837b312d89bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouncilOfAdvisors
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
