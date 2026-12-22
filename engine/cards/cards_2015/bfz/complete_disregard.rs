// Generated from the card store by `just card header`: notes go below the end marker.
//! Complete Disregard {2}{B}
//! Instant
//!
//! Devoid (This card has no color.)
//! Exile target creature with power 3 or less.
// End of the generated card header.
// Phase draft 8bb9de359034: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompleteDisregard
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
        ))
        .effect(&exile(target()))])
    .card();
