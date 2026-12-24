// Generated from the card store by `just card header`: notes go below the end marker.
//! Koilos Roc {4}{U}
//! Creature — Bird, 3/3
//!
//! Flash
//! Flying
//! When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 5ff7b771f51f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::KoilosRoc
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&create_tapped_tokens(you(), &POWERSTONE, 1))])
    .card()
    .creating(&[&POWERSTONE]);
