// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Vengeance {1}{W}
//! Sorcery
//!
//! Destroy target tapped creature.
// End of the generated card header.
// Phase draft 8d66678ec93c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakeVengeance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
