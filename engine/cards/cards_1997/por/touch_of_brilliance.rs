// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch of Brilliance {3}{U}
//! Sorcery
//!
//! Draw two cards.
// End of the generated card header.
// Phase draft f54bd367ca5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TouchOfBrilliance
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
