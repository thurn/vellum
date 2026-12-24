// Generated from the card store by `just card header`: notes go below the end marker.
//! Reprisal {1}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater. It can't be regenerated.
// End of the generated card header.
// Provisional (unread bb7ae6e16caf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reprisal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
