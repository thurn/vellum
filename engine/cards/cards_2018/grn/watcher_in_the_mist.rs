// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher in the Mist {3}{U}{U}
//! Creature — Spirit, 3/4
//!
//! Flying
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 26efa0b266d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatcherInTheMist
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&surveil(you(), 2))])
    .card();
