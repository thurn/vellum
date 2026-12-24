// Generated from the card store by `just card header`: notes go below the end marker.
//! Index {U}
//! Sorcery
//!
//! Look at the top five cards of your library, then put them back in any order.
// End of the generated card header.
// Provisional (unread 00dd4a43304b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Index
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .effect(&reorder_top(you(), 5))])
    .card();
