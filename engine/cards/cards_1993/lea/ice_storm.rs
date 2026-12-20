// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Storm {2}{G}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Phase draft ef4d518ad889: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
