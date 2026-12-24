// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallant Citizen {G/W}{G/W}
//! Creature — Human Citizen, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 805c06f2ae64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallantCitizen
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
