// Generated from the card store by `just card header`: notes go below the end marker.
//! Divination {2}{U}
//! Sorcery
//!
//! Draw two cards.
// End of the generated card header.
// Provisional (unread 018a00da2ff0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Divination
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
