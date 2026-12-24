// Generated from the card store by `just card header`: notes go below the end marker.
//! Careful Study {U}
//! Sorcery
//!
//! Draw two cards, then discard two cards.
// End of the generated card header.
// Provisional (unread 54939bc3c248, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarefulStudy
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 2)]))])
    .card();
