// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Reminiscence {3}{U}
//! Sorcery
//!
//! Draw three cards, then discard a card.
// End of the generated card header.
// Provisional (unread 5f44c56912e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralReminiscence
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
