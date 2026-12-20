// Generated from the card store by `just card header`: notes go below the end marker.
//! Smash {2}{R}
//! Instant
//!
//! Destroy target artifact.
//! Draw a card.
// End of the generated card header.
// Phase draft 70bf4a227f5f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .card();
