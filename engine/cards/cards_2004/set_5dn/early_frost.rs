// Generated from the card store by `just card header`: notes go below the end marker.
//! Early Frost {1}{U}
//! Instant
//!
//! Tap up to three target lands.
// End of the generated card header.
// Provisional (unread ae8d413ec034, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarlyFrost
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
