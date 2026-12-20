// Generated from the card store by `just card header`: notes go below the end marker.
//! Divination {2}{U}
//! Sorcery
//!
//! Draw two cards.
// End of the generated card header.
// Phase draft 018a00da2ff0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Divination
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
