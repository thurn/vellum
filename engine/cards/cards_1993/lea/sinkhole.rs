// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinkhole {B}{B}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Phase draft fb6dd37286f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sinkhole
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
