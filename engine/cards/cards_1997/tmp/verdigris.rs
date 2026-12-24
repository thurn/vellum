// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdigris {2}{G}
//! Instant
//!
//! Destroy target artifact.
// End of the generated card header.
// Provisional (unread 65d6dd294a55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Verdigris
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
