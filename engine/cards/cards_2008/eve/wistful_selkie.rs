// Generated from the card store by `just card header`: notes go below the end marker.
//! Wistful Selkie {G/U}{G/U}{G/U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 8eec562303c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WistfulSelkie
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
