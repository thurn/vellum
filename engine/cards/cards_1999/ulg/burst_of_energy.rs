// Generated from the card store by `just card header`: notes go below the end marker.
//! Burst of Energy {W}
//! Instant
//!
//! Untap target permanent.
// End of the generated card header.
// Provisional (unread ba868844631a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurstOfEnergy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Untap(target()))])
    .card();
