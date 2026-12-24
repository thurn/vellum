// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo's Deadly Slice {1}{B}{B}
//! Instant
//!
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread 1a7a87ba8bf1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BilbosDeadlySlice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
