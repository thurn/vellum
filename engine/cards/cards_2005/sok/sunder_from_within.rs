// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunder from Within {2}{R}{R}
//! Sorcery — Arcane
//!
//! Destroy target artifact or land.
// End of the generated card header.
// Phase draft 26ef0124ea2a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunderFromWithin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target()))])
    .card();
