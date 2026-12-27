// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Negative {U}{U}{R}
//! Instant
//!
//! Counter up to two target spells.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoubleNegative
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Spell, Filter::Any))
        .effect(&counter(target()))])
    .card();
