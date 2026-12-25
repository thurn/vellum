// Generated from the card store by `just card header`: notes go below the end marker.
//! Upheaval {4}{U}{U}
//! Sorcery
//!
//! Return all permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread 5b6b2def04f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Upheaval
    .abilities(&[Ability::spell().effect(&return_to_hand(permanents(Filter::Any)))])
    .card();
