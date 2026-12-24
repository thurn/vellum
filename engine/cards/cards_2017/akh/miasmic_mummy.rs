// Generated from the card store by `just card header`: notes go below the end marker.
//! Miasmic Mummy {1}{B}
//! Creature — Zombie Jackal, 2/2
//!
//! When this creature enters, each player discards a card.
// End of the generated card header.
// Provisional (unread 85df6d93e35e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiasmicMummy
    .abilities(&[when_enters(&discard(each_player(), 1))])
    .card();
