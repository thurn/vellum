// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillage {1}{R}{R}
//! Sorcery
//!
//! Destroy target artifact or land. It can't be regenerated.
// End of the generated card header.
// Phase draft bdbe866a83cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pillage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
