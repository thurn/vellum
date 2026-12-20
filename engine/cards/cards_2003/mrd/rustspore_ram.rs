// Generated from the card store by `just card header`: notes go below the end marker.
//! Rustspore Ram {4}
//! Artifact Creature — Sheep, 1/3
//!
//! When this creature enters, destroy target Equipment.
// End of the generated card header.
// Phase draft ac817fedef8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustsporeRam
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Equipment),
        ))
        .effect(&destroy(target()))])
    .card();
