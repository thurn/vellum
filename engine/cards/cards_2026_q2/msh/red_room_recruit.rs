// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Room Recruit {1}{B}
//! Creature — Human Spy Villain, 1/2
//!
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread 49ddf881cb10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedRoomRecruit
    .abilities(&[when_enters(&connives(this()))])
    .card();
