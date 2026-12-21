// Generated from the card store by `just card header`: notes go below the end marker.
//! Whitesun's Passage {1}{W}
//! Instant
//!
//! You gain 5 life.
// End of the generated card header.
// Phase draft 46dd80bf6390: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhitesunsPassage
    .abilities(&[Ability::spell().effect(&gain_life(you(), 5))])
    .card();
