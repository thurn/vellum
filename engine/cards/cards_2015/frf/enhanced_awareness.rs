// Generated from the card store by `just card header`: notes go below the end marker.
//! Enhanced Awareness {4}{U}
//! Instant
//!
//! Draw three cards, then discard a card.
// End of the generated card header.
// Provisional (unread 6b739b60bc73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnhancedAwareness
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
