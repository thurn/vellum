// Generated from the card store by `just card header`: notes go below the end marker.
//! Sibsig Icebreakers {2}{B}
//! Creature — Zombie, 2/3
//!
//! When this creature enters, each player discards a card.
// End of the generated card header.
// Provisional (unread 1ee03160d6f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SibsigIcebreakers
    .abilities(&[when_enters(&discard(each_player(), 1))])
    .card();
