// Generated from the card store by `just card header`: notes go below the end marker.
//! Cancel {1}{U}{U}
//! Instant
//!
//! Counter target spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cancel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
