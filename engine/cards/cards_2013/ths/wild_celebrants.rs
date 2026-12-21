// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Celebrants {3}{R}{R}
//! Creature — Satyr, 5/3
//!
//! When this creature enters, you may destroy target artifact.
// End of the generated card header.
// Phase draft 1ae3a5786b1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildCelebrants
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
