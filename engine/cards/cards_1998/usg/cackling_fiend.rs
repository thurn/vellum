// Generated from the card store by `just card header`: notes go below the end marker.
//! Cackling Fiend {2}{B}{B}
//! Creature — Zombie, 2/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Phase draft 84b384341e37: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CacklingFiend
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
