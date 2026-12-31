// Generated from the card store by `just card header`: notes go below the end marker.
//! Indestructible Aura {W}
//! Instant
//!
//! Prevent all damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndestructibleAura
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&prevent_all_damage(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
