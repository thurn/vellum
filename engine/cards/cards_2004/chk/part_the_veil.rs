// Generated from the card store by `just card header`: notes go below the end marker.
//! Part the Veil {3}{U}
//! Instant — Arcane
//!
//! Return all creatures you control to their owner's hand.
// End of the generated card header.
// Provisional (unread 9ba3ecb7dcae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PartTheVeil
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
