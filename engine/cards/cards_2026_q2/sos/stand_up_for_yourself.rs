// Generated from the card store by `just card header`: notes go below the end marker.
//! Stand Up for Yourself {2}{W}
//! Instant
//!
//! Destroy target creature with power 3 or greater.
// End of the generated card header.
// Phase draft 97720a8d9f3e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StandUpForYourself
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(3)]),
        ))
        .effect(&destroy(target()))])
    .card();
