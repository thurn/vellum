// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimate Price {1}{B}
//! Instant
//!
//! Destroy target monocolored creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltimatePrice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::ColorCount(1),
        ])))
        .effect(&destroy(target()))])
    .card();
