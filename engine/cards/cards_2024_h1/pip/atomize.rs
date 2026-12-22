// Generated from the card store by `just card header`: notes go below the end marker.
//! Atomize {2}{B}{G}
//! Instant
//!
//! Destroy target nonland permanent. Proliferate. (Choose any number of permanents and/or players,
//! then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 291ea49373bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Atomize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[destroy(target()), Effect::Proliferate]))])
    .card();
