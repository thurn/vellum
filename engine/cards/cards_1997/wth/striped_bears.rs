// Generated from the card store by `just card header`: notes go below the end marker.
//! Striped Bears {3}{G}
//! Creature — Bear, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 7e21195bc16f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StripedBears
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
