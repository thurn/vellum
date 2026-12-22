// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Manipulation {3}{U}{U}
//! Sorcery
//!
//! Take an extra turn after this one.
// End of the generated card header.
// Phase draft c1cf47d8b4b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalManipulation
    .abilities(&[Ability::spell().effect(&extra_turn(you()))])
    .card();
