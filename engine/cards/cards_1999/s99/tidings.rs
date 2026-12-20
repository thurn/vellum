// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidings {3}{U}{U}
//! Sorcery
//!
//! Draw four cards.
// End of the generated card header.
// Phase draft 4165a90179d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tidings
    .abilities(&[Ability::spell().effect(&draw(you(), 4))])
    .card();
