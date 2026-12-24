// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Death {4}{B}
//! Instant
//!
//! Exile target creature.
// End of the generated card header.
// Provisional (unread 0a86f005c936, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .card();
