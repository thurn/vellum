// Generated from the card store by `just card header`: notes go below the end marker.
//! Reach Through Mists {U}
//! Instant — Arcane
//!
//! Draw a card.
// End of the generated card header.
// Provisional (unread 65aec7a94807, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReachThroughMists
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .card();
