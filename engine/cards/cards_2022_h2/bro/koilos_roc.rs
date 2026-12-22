// Generated from the card store by `just card header`: notes go below the end marker.
//! Koilos Roc {4}{U}
//! Creature — Bird, 3/3
//!
//! Flash
//! Flying
//! When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Phase draft 5ff7b771f51f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::KoilosRoc
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&create_tapped_tokens(you(), &POWERSTONE, 1))])
    .card()
    .creating(&[&POWERSTONE]);
