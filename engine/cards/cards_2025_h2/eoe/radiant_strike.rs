// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Strike {3}{W}
//! Instant
//!
//! Destroy target artifact or tapped creature. You gain 3 life.
// End of the generated card header.
// Phase draft c78ac2cbc97a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
