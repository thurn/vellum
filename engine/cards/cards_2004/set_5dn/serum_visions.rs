// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Visions {U}
//! Sorcery
//!
//! Draw a card. Scry 2.
// End of the generated card header.
// Provisional (unread 375340b18d4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumVisions
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 1), scry(you(), 2)]))])
    .card();
