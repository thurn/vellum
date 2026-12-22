// Generated from the card store by `just card header`: notes go below the end marker.
//! Jewel Thief {2}{G}
//! Creature — Cat Rogue, 3/3
//!
//! Vigilance, trample
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Phase draft cc83aa47ba8a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::JewelThief
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
