// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Upheaval {3}{R}
//! Instant
//!
//! Destroy target land.
// End of the generated card header.
// Provisional (unread 1d1380281778, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicUpheaval
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
