// Generated from the card store by `just card header`: notes go below the end marker.
//! Raffine's Informant {1}{W}
//! Creature — Human Wizard, 2/1
//!
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread 5da8277c2456, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaffinesInformant
    .abilities(&[when_enters(&connives(this()))])
    .card();
