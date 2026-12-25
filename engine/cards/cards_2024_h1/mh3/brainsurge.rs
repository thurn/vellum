// Generated from the card store by `just card header`: notes go below the end marker.
//! Brainsurge {2}{U}
//! Instant
//!
//! Draw four cards, then put two cards from your hand on top of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brainsurge
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 4), put_back(you(), 2)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
