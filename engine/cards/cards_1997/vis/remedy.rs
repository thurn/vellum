// Generated from the card store by `just card header`: notes go below the end marker.
//! Remedy {1}{W}
//! Instant
//!
//! Prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you
//! choose.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::Remedy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 5))
        .effect(&prevent_next_damage_divided(&Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::Fixed(5),
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
