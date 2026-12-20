// Generated from the card store by `just card header`: notes go below the end marker.
//! Bring to Trial {2}{W}
//! Sorcery
//!
//! Exile target creature with power 4 or greater.
// End of the generated card header.
// Phase draft 8a3151017c91: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringToTrial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&exile(target()))])
    .card();
