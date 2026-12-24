// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Skullkeeper {1}{U}
//! Creature — Snake Shaman, 2/1
//!
//! When this creature enters, mill two cards.
// End of the generated card header.
// Provisional (unread 16f7fe4cd7b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiSkullkeeper
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
