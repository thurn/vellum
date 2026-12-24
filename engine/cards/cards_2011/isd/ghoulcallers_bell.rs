// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulcaller's Bell {1}
//! Artifact
//!
//! {T}: Each player mills a card.
// End of the generated card header.
// Provisional (unread dc733204e8c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhoulcallersBell
    .abilities(&[Ability::activated(Cost::TAP).effect(&mill(each_player(), 1))])
    .card();
