// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Walk {1}{U}
//! Sorcery
//!
//! Take an extra turn after this one.
// End of the generated card header.
// Phase draft 4f18bdc44669: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeWalk
    .abilities(&[Ability::spell().effect(&extra_turn(you()))])
    .card();
