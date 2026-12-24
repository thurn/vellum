// Generated from the card store by `just card header`: notes go below the end marker.
//! Catalog {2}{U}
//! Instant
//!
//! Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (unread 5cd862a86645, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Catalog
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 1)]))])
    .card();
