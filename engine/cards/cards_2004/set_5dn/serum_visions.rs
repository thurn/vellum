// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Visions {U}
//! Sorcery
//!
//! Draw a card. Scry 2.
// End of the generated card header.
// Phase draft 375340b18d4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumVisions
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 1), scry(you(), 2)]))])
    .card();
