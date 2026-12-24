// Generated from the card store by `just card header`: notes go below the end marker.
//! Rack and Ruin {2}{R}
//! Instant
//!
//! Destroy two target artifacts.
// End of the generated card header.
// Provisional (unread 027fc3101aa7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RackAndRuin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
