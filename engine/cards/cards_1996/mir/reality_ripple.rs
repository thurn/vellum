// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Ripple {1}{U}
//! Instant
//!
//! Target artifact, creature, or land phases out. (While it's phased out, it's treated as though it
//! doesn't exist. It phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Phase draft 8eb7713df575: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityRipple
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&phase_out(target()))])
    .card();
