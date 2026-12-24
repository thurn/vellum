// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Retrieval Unit {4}
//! Artifact Creature — Construct, 2/3
//!
//! When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 5784babbdb2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::StoneRetrievalUnit
    .abilities(&[when_enters(&create_tapped_tokens(you(), &POWERSTONE, 1))])
    .card()
    .creating(&[&POWERSTONE]);
