// Generated from the card store by `just card header`: notes go below the end marker.
//! Psionic Snoop {2}{U}
//! Creature — Human Rogue, 0/3
//!
//! Flash
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread 0c94ce73d096, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsionicSnoop
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&connives(this()))])
    .card();
