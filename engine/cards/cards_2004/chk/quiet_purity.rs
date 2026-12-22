// Generated from the card store by `just card header`: notes go below the end marker.
//! Quiet Purity {W}
//! Instant — Arcane
//!
//! Destroy target enchantment.
// End of the generated card header.
// Phase draft 0feaa9b9c0d5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuietPurity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
