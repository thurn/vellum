// Generated from the card store by `just card header`: notes go below the end marker.
//! Crested Herdcaller {3}{G}{G}
//! Creature — Dinosaur, 3/3
//!
//! Trample
//! When this creature enters, create a 3/3 green Dinosaur creature token with trample.
// End of the generated card header.
// Phase draft 1c03e1440075: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Crested Herdcaller
static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::CrestedHerdcaller
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &DINOSAUR, 1))])
    .card()
    .creating(&[&DINOSAUR]);
