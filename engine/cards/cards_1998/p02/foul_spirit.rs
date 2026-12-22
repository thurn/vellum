// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Spirit {2}{B}
//! Creature — Spirit, 3/2
//!
//! Flying
//! When this creature enters, sacrifice a land.
// End of the generated card header.
// Phase draft 30a9451d5d97: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sacrifice_chosen(
        you(),
        Filter::Types(Types::LAND),
        1,
    ))])
    .card();
