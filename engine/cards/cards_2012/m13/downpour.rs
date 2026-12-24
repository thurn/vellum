// Generated from the card store by `just card header`: notes go below the end marker.
//! Downpour {1}{U}
//! Instant
//!
//! Tap up to three target creatures.
// End of the generated card header.
// Provisional (unread 4c8850b97d5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Downpour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
