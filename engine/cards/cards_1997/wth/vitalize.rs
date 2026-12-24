// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitalize {G}
//! Instant
//!
//! Untap all creatures you control.
// End of the generated card header.
// Provisional (unread c5d7e0fb58ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vitalize
    .abilities(&[
        Ability::spell().effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
