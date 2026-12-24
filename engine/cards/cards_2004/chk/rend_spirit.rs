// Generated from the card store by `just card header`: notes go below the end marker.
//! Rend Spirit {2}{B}
//! Instant
//!
//! Destroy target Spirit.
// End of the generated card header.
// Provisional (unread 55476c89d9ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RendSpirit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Spirit),
        ))
        .effect(&destroy(target()))])
    .card();
