// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunnel {R}
//! Instant
//!
//! Destroy target Wall. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 4e2efb538560, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tunnel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
