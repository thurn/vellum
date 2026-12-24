// Generated from the card store by `just card header`: notes go below the end marker.
//! Wander Off {3}{B}
//! Instant
//!
//! Exile target creature.
// End of the generated card header.
// Provisional (unread e96e1e6e0f9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderOff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .card();
