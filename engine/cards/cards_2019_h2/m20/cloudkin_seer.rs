// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudkin Seer {2}{U}
//! Creature — Elemental Wizard, 2/1
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread fd421be250ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudkinSeer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
