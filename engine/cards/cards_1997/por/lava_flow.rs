// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Flow {3}{R}{R}
//! Sorcery
//!
//! Destroy target creature or land.
// End of the generated card header.
// Phase draft 4f02f0d7d640: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaFlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target()))])
    .card();
