// Generated from the card store by `just card header`: notes go below the end marker.
//! Naga Oracle {3}{U}
//! Creature — Snake Cleric, 2/4
//!
//! When this creature enters, surveil 3. (Look at the top three cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread b36867a42a6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NagaOracle
    .abilities(&[when_enters(&surveil(you(), 3))])
    .card();
