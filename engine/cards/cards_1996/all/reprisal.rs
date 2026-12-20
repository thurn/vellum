// Generated from the card store by `just card header`: notes go below the end marker.
//! Reprisal {1}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater. It can't be regenerated.
// End of the generated card header.
// Phase draft bb7ae6e16caf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reprisal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
