// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexpected Assistance {3}{U}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Draw three cards, then discard a card.
// End of the generated card header.
// Phase draft 69d03e0715dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexpectedAssistance
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
