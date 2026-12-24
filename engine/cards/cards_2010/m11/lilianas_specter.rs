// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Specter {1}{B}{B}
//! Creature — Specter, 2/1
//!
//! Flying
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Provisional (unread c347a84238fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
