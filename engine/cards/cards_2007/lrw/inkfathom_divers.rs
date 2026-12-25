// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkfathom Divers {3}{U}{U}
//! Creature — Merfolk Soldier, 3/3
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! When this creature enters, look at the top four cards of your library, then put them back in any
//! order.
// End of the generated card header.
// Provisional (unread f337af082028, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InkfathomDivers
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[when_enters(&reorder_top(you(), 4))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
