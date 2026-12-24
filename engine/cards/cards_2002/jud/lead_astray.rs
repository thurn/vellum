// Generated from the card store by `just card header`: notes go below the end marker.
//! Lead Astray {1}{W}
//! Instant
//!
//! Tap up to two target creatures.
// End of the generated card header.
// Phase draft 222bb8cce142: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
