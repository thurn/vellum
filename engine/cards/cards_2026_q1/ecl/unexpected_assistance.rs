// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexpected Assistance {3}{U}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Draw three cards, then discard a card.
// End of the generated card header.
// Provisional (unread 69d03e0715dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexpectedAssistance
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
