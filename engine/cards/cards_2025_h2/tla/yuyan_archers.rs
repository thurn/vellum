// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuyan Archers {1}{R}
//! Creature — Human Archer, 3/1
//!
//! Reach
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread c21963d6d0cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YuyanArchers
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
