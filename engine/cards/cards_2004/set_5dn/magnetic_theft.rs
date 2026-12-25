// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnetic Theft {R}
//! Instant
//!
//! Attach target Equipment to target creature. (Control of the Equipment doesn't change.)
// End of the generated card header.
// Provisional (unread cfeb87c4e07a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagneticTheft
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Equipment)),
            TargetSpec::creature(),
        ])
        .effect(&attach(target(), nth_target(1)))])
    .card();
