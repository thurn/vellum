// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaver Ambush {2}{B}
//! Instant
//!
//! Exile target creature with power 3 or less.
// End of the generated card header.
// Phase draft 997d00524072: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReaverAmbush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
        ))
        .effect(&exile(target()))])
    .card();
