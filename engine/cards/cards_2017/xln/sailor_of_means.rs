// Generated from the card store by `just card header`: notes go below the end marker.
//! Sailor of Means {2}{U}
//! Creature — Human Pirate, 1/4
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Phase draft b7674b75d54a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SailorOfMeans
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
