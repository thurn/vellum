// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Tawnyback {2/G}{2/U}{2/R}
//! Creature — Beast, 4/3
//!
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemurTawnyback
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
