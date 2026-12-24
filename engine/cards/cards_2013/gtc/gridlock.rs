// Generated from the card store by `just card header`: notes go below the end marker.
//! Gridlock {X}{U}
//! Instant
//!
//! Tap X target nonland permanents.
// End of the generated card header.
// Provisional (unread 9da273afac67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gridlock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
