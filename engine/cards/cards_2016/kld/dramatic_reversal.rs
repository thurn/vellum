// Generated from the card store by `just card header`: notes go below the end marker.
//! Dramatic Reversal {1}{U}
//! Instant
//!
//! Untap all nonland permanents you control.
// End of the generated card header.
// Phase draft 2a3f33ddfce8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DramaticReversal
    .abilities(&[
        Ability::spell().effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
