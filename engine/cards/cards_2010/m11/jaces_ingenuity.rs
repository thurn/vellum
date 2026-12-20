// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Ingenuity {3}{U}{U}
//! Instant
//!
//! Draw three cards.
// End of the generated card header.
// Phase draft 58a5290c205e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesIngenuity
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
