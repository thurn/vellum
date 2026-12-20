// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Reminiscence {3}{U}
//! Sorcery
//!
//! Draw three cards, then discard a card.
// End of the generated card header.
// Phase draft 5f44c56912e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralReminiscence
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
