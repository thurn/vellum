// Generated from the card store by `just card header`: notes go below the end marker.
//! Caustic Rain {2}{B}{B}
//! Sorcery
//!
//! Exile target land.
// End of the generated card header.
// Phase draft 4ec1f6e79cbb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CausticRain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&exile(target()))])
    .card();
