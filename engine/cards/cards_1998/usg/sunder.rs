// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunder {3}{U}{U}
//! Instant
//!
//! Return all lands to their owners' hands.
// End of the generated card header.
// Provisional (unread 8a84fa0cb946, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunder
    .abilities(&[Ability::spell().effect(&return_to_hand(permanents(Filter::Types(Types::LAND))))])
    .card();
