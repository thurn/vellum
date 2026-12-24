// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophet of the Peak {6}
//! Artifact Creature — Cat, 5/5
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 4dec8de7b4b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProphetOfThePeak
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
