// Generated from the card store by `just card header`: notes go below the end marker.
//! Evacuation {3}{U}{U}
//! Instant
//!
//! Return all creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread c3ad1f6f5287, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Evacuation
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::Types(Types::CREATURE))))
    ])
    .card();
