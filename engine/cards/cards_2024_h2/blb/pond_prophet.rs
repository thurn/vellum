// Generated from the card store by `just card header`: notes go below the end marker.
//! Pond Prophet {G/U}{G/U}
//! Creature — Frog Advisor, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 11af0d78a7b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PondProphet
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
