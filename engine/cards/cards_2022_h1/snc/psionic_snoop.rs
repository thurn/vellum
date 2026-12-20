// Generated from the card store by `just card header`: notes go below the end marker.
//! Psionic Snoop {2}{U}
//! Creature — Human Rogue, 0/3
//!
//! Flash
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 0c94ce73d096: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsionicSnoop
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&connives(this()))])
    .card();
