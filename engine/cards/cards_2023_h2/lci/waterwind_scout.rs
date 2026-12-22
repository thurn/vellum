// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterwind Scout {2}{U}
//! Creature — Merfolk Scout, 2/2
//!
//! Flying
//! When this creature enters, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this
//! token: Target creature you control explores. Activate only as a sorcery.")
// End of the generated card header.
// Phase draft 1364197258e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::MAP;

pub static CARD: CardDef = Printed::WaterwindScout
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &MAP, 1))])
    .card()
    .creating(&[&MAP]);
