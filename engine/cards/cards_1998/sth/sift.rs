// Generated from the card store by `just card header`: notes go below the end marker.
//! Sift {3}{U}
//! Sorcery
//!
//! Draw three cards, then discard a card.
// End of the generated card header.
// Provisional (unread a8ac7f1b412b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sift
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
