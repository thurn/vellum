// Generated from the card store by `just card header`: notes go below the end marker.
//! Excoriate {3}{W}
//! Sorcery
//!
//! Exile target tapped creature.
// End of the generated card header.
// Phase draft 0f20398d56aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Excoriate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&exile(target()))])
    .card();
