// Generated from the card store by `just card header`: notes go below the end marker.
//! Plundering Predator {4}{R}
//! Creature — Dragon, 3/3
//!
//! Flying
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft 7bc614297fac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlunderingPredator
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
