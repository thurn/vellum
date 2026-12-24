// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Informant {2}{U}
//! Creature — Human Rogue, 1/4
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 5b55cfa508f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirInformant
    .abilities(&[when_enters(&surveil(you(), 2))])
    .card();
