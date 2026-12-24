// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindly Customer {1}{W}
//! Creature — Human Citizen, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 4900880ca1c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KindlyCustomer
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
