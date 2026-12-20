// Generated from the card store by `just card header`: notes go below the end marker.
//! Careful Study {U}
//! Sorcery
//!
//! Draw two cards, then discard two cards.
// End of the generated card header.
// Phase draft 54939bc3c248: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarefulStudy
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 2)]))])
    .card();
