// Generated from the card store by `just card header`: notes go below the end marker.
//! Dramatic Reversal {1}{U}
//! Instant
//!
//! Untap all nonland permanents you control.
// End of the generated card header.
// Provisional (unread 2a3f33ddfce8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DramaticReversal
    .abilities(&[
        Ability::spell().effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
