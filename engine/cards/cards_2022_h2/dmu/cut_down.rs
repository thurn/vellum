// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut Down {B}
//! Instant
//!
//! Destroy target creature with total power and toughness 5 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutDown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            total_power_and_toughness_at_most(5),
        ])))
        .effect(&destroy(target()))])
    .card();
