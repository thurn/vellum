// Generated from the card store by `just card header`: notes go below the end marker.
//! Sungold Barrage {2}{W}
//! Instant
//!
//! Destroy target creature with toughness 4 or greater.
// End of the generated card header.
// Phase draft bb9272c122d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SungoldBarrage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
        ))
        .effect(&destroy(target()))])
    .card();
