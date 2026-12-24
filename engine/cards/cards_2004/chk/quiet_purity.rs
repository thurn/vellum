// Generated from the card store by `just card header`: notes go below the end marker.
//! Quiet Purity {W}
//! Instant — Arcane
//!
//! Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 0feaa9b9c0d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuietPurity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
