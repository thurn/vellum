// Generated from the card store by `just card header`: notes go below the end marker.
//! Demystify {W}
//! Instant
//!
//! Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 2faebcacf8bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Demystify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
