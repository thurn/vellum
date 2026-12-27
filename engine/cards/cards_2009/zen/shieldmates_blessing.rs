// Generated from the card store by `just card header`: notes go below the end marker.
//! Shieldmate's Blessing {W}
//! Instant
//!
//! Prevent the next 3 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldmatesBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage_to_any_target(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
