// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrap in Vigor {1}{G}
//! Instant
//!
//! Regenerate each creature you control.
// End of the generated card header.
// Provisional (unread 142d829cf2b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrapInVigor
    .abilities(&[
        Ability::spell().effect(&regenerate(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
