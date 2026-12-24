// Generated from the card store by `just card header`: notes go below the end marker.
//! Omenspeaker {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 4161216d2c67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Omenspeaker
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
