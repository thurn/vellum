// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Tactician {4}{W}
//! Creature — Bird Soldier, 2/3
//!
//! Flying
//! When this creature enters, bolster 1. (Choose a creature with the least toughness among
//! creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 8622ec05b3ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenTactician
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&bolster(1))])
    .card();
