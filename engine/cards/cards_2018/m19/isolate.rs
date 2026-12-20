// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolate {W}
//! Instant
//!
//! Exile target permanent with mana value 1.
// End of the generated card header.
// Phase draft d024e27052a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Isolate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, mana_value_is(1)))
        .effect(&exile(target()))])
    .card();
