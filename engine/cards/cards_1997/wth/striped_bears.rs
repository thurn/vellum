// Generated from the card store by `just card header`: notes go below the end marker.
//! Striped Bears {3}{G}
//! Creature — Bear, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 7e21195bc16f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StripedBears
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
