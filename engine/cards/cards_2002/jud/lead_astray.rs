// Generated from the card store by `just card header`: notes go below the end marker.
//! Lead Astray {1}{W}
//! Instant
//!
//! Tap up to two target creatures.
// End of the generated card header.
// Provisional (unread 222bb8cce142, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeadAstray
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
