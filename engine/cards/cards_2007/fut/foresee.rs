// Generated from the card store by `just card header`: notes go below the end marker.
//! Foresee {3}{U}
//! Sorcery
//!
//! Scry 4, then draw two cards.
// End of the generated card header.
// Phase draft 16e4378d4da8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Foresee
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 4), draw(you(), 2)]))])
    .card();
