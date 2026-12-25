// Generated from the card store by `just card header`: notes go below the end marker.
//! Index {U}
//! Sorcery
//!
//! Look at the top five cards of your library, then put them back in any order.
// End of the generated card header.
// Provisional (unread 7dd3d7286286, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Index
    .abilities(&[Ability::spell().effect(&reorder_top(you(), 5))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
