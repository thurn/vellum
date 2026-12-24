// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade Banish {3}{W}
//! Instant
//!
//! Exile target creature with power 4 or greater.
// End of the generated card header.
// Provisional (unread 65731c944ee2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeBanish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&exile(target()))])
    .card();
