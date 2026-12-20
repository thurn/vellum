// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Predation {2}{G}
//! Instant
//!
//! Destroy target creature with flying. You gain 2 life.
// End of the generated card header.
// Phase draft e96fa5e4b78f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialPredation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
