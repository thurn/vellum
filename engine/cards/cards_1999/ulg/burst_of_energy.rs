// Generated from the card store by `just card header`: notes go below the end marker.
//! Burst of Energy {W}
//! Instant
//!
//! Untap target permanent.
// End of the generated card header.
// Phase draft ba868844631a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurstOfEnergy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Untap(target()))])
    .card();
