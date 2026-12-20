// Generated from the card store by `just card header`: notes go below the end marker.
//! Bedevil {B}{B}{R}
//! Instant
//!
//! Destroy target artifact, creature, or planeswalker.
// End of the generated card header.
// Phase draft 8f24cc714e1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bedevil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
