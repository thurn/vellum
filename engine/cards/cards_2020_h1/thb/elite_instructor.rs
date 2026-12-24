// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Instructor {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 97e8e53e4110, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteInstructor
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
