// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Light {W}
//! Instant
//!
//! Destroy target attacking or blocking creature with power 2 or less.
// End of the generated card header.
// Phase draft 03c7c50d090d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                power_at_most(2),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
