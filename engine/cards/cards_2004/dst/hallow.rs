// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallow {W}
//! Instant
//!
//! Prevent all damage target spell would deal this turn. You gain life equal to the damage
//! prevented this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hallow
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&prevent_damage_by_target_then(Prevention::All, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&gain_prevented_life()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
