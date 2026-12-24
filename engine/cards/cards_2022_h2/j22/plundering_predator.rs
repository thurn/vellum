// Generated from the card store by `just card header`: notes go below the end marker.
//! Plundering Predator {4}{R}
//! Creature — Dragon, 3/3
//!
//! Flying
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 7bc614297fac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlunderingPredator
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
