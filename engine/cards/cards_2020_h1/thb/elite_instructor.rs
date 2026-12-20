// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Instructor {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 97e8e53e4110: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteInstructor
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
