// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Shepherd {5}{W}
//! Creature — Angel, 3/3
//!
//! Flying, vigilance
//! Cycling {W} ({W}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 4611ca36192c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedShepherd
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::cycling(mana("{W}"))])
    .card();
