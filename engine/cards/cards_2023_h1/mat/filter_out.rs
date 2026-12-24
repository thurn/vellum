// Generated from the card store by `just card header`: notes go below the end marker.
//! Filter Out {1}{U}{U}
//! Instant
//!
//! Return all noncreature, nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread 854a0a9c33ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FilterOut
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Not(&Filter::Types(Types::LAND)),
        ])))),
    ])
    .card();
