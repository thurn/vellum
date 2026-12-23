// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravnica at War {3}{W}
//! Sorcery
//!
//! Exile all multicolored permanents.
// End of the generated card header.
// Phase draft 5dd027074f58: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavnicaAtWar
    .abilities(&[Ability::spell().effect(&exile(permanents(Filter::Multicolored)))])
    .card();
