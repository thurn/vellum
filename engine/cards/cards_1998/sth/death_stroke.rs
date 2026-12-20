// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Stroke {B}{B}
//! Sorcery
//!
//! Destroy target tapped creature.
// End of the generated card header.
// Phase draft 2ed0f0b76225: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathStroke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
