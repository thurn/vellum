// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Owl {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, look at the top four cards of your library, then put them back in any
//! order.
// End of the generated card header.
// Provisional (unread 22c787790fe7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpireOwl
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&reorder_top(you(), 4))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
