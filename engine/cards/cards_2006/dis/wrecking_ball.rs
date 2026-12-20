// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrecking Ball {2}{B}{R}
//! Instant
//!
//! Destroy target creature or land.
// End of the generated card header.
// Phase draft db70e053de0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreckingBall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target()))])
    .card();
