// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Inspector {3}{U}
//! Creature — Bird Rogue, 2/3
//!
//! Flying
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread 160c7d78cb2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoInspector
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&connives(this()))])
    .card();
