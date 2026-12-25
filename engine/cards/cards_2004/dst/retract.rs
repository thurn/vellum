// Generated from the card store by `just card header`: notes go below the end marker.
//! Retract {U}
//! Instant
//!
//! Return all artifacts you control to their owner's hand.
// End of the generated card header.
// Provisional (unread 66e46486ba7f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Retract
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
