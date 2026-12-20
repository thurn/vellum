// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubble Reading {3}{R}
//! Sorcery
//!
//! Destroy target land. Scry 2.
// End of the generated card header.
// Phase draft 087df6a05ed3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubbleReading
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 2)]))])
    .card();
