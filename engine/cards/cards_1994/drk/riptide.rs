// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide {U}
//! Instant
//!
//! Tap all blue creatures.
// End of the generated card header.
// Provisional (unread 1e7c733979d7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Riptide
    .abilities(&[
        Ability::spell().effect(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLUE),
        ])))),
    ])
    .card();
