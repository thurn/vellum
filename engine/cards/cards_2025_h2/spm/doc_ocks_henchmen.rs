// Generated from the card store by `just card header`: notes go below the end marker.
//! Doc Ock's Henchmen {2}{U}
//! Creature — Human Villain, 2/1
//!
//! Flash
//! Whenever this creature attacks, it connives. (Draw a card, then discard a card. If you discarded
//! a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft f3847b57d3d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DocOcksHenchmen
    .keywords(Keywords::FLASH)
    .abilities(&[whenever_attacks(&connives(this()))])
    .card();
