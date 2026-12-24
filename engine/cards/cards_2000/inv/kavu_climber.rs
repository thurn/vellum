// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Climber {3}{G}{G}
//! Creature — Kavu, 3/3
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 2ef237dc1e96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuClimber
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
