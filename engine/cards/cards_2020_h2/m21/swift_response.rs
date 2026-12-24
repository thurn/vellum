// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Response {1}{W}
//! Instant
//!
//! Destroy target tapped creature.
// End of the generated card header.
// Provisional (unread 20c5c615c84a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftResponse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
