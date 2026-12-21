// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero's Downfall {1}{B}{B}
//! Instant
//!
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Phase draft b9f0cecc1d26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerosDownfall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
