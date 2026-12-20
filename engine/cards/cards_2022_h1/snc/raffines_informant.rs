// Generated from the card store by `just card header`: notes go below the end marker.
//! Raffine's Informant {1}{W}
//! Creature — Human Wizard, 2/1
//!
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 5da8277c2456: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaffinesInformant
    .abilities(&[when_enters(&connives(this()))])
    .card();
