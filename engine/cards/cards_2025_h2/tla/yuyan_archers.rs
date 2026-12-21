// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuyan Archers {1}{R}
//! Creature — Human Archer, 3/1
//!
//! Reach
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft c21963d6d0cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YuyanArchers
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
