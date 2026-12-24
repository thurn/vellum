// Generated from the card store by `just card header`: notes go below the end marker.
//! Smelt {R}
//! Instant
//!
//! Destroy target artifact.
// End of the generated card header.
// Provisional (unread dba5d8331cf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smelt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
