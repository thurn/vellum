// Generated from the card store by `just card header`: notes go below the end marker.
//! Weave Fate {3}{U}
//! Instant
//!
//! Draw two cards.
// End of the generated card header.
// Provisional (unread 4ad5bfd36529, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaveFate
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
