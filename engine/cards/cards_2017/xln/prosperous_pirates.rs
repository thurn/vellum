// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperous Pirates {4}{U}
//! Creature — Human Pirate, 3/4
//!
//! When this creature enters, create two Treasure tokens. (They're artifacts with "{T}, Sacrifice
//! this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 048b308ec966: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ProsperousPirates
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 2))])
    .card()
    .creating(&[&TREASURE]);
