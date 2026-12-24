// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolate {W}
//! Instant
//!
//! Exile target permanent with mana value 1.
// End of the generated card header.
// Provisional (unread d024e27052a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Isolate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, mana_value_is(1)))
        .effect(&exile(target()))])
    .card();
