// Generated from the card store by `just card header`: notes go below the end marker.
//! Asphyxiate {1}{B}{B}
//! Sorcery
//!
//! Destroy target untapped creature.
// End of the generated card header.
// Phase draft 346849a65592: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Asphyxiate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
        ))
        .effect(&destroy(target()))])
    .card();
