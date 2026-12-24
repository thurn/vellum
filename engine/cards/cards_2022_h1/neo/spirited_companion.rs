// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirited Companion {1}{W}
//! Enchantment Creature — Dog, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 6fb588cc1cd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritedCompanion
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
