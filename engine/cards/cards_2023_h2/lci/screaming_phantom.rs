// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Phantom {2}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! Whenever this creature attacks, mill a card. (Put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Phase draft 422b403b9599: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamingPhantom
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&mill(you(), 1))])
    .card();
