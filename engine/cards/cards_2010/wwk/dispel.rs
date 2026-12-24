// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispel {U}
//! Instant
//!
//! Counter target instant spell.
// End of the generated card header.
// Provisional (unread 77021511efd4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dispel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::INSTANT),
        ))
        .effect(&counter(target()))])
    .card();
