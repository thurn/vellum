// Generated from the card store by `just card header`: notes go below the end marker.
//! Runewing {3}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft e71d07050b86: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Runewing
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
