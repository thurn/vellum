// Generated from the card store by `just card header`: notes go below the end marker.
//! Fissure {3}{R}{R}
//! Instant
//!
//! Destroy target creature or land. It can't be regenerated.
// End of the generated card header.
// Phase draft addeb89c61dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fissure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
