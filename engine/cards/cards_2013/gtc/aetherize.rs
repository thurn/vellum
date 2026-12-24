// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherize {3}{U}
//! Instant
//!
//! Return all attacking creatures to their owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aetherize
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])))),
    ])
    .card();
