// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Racketeer {2}{R}
//! Creature — Lizard Rogue, 2/1
//!
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 02eead7d9ec1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoRacketeer
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
