// Generated from the card store by `just card header`: notes go below the end marker.
//! Council of Advisors {2}{U}
//! Creature — Human Advisor, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 837b312d89bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouncilOfAdvisors
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
