// Generated from the card store by `just card header`: notes go below the end marker.
//! Deluge {2}{U}
//! Instant
//!
//! Tap all creatures without flying.
// End of the generated card header.
// Provisional (unread 571362773aab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deluge
    .abilities(&[
        Ability::spell().effect(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ])))),
    ])
    .card();
