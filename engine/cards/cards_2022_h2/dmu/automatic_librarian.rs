// Generated from the card store by `just card header`: notes go below the end marker.
//! Automatic Librarian {3}
//! Artifact Creature — Construct, 3/2
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread b938aced1f3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AutomaticLibrarian
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
