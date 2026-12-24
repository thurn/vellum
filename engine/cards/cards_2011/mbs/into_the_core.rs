// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Core {2}{R}{R}
//! Instant
//!
//! Exile two target artifacts.
// End of the generated card header.
// Provisional (unread 9ff6275a2438, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheCore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&exile(target()))])
    .card();
