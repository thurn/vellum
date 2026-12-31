// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Giant {5}{R}
//! Creature — Giant, 4/4
//!
//! If this creature is unblocked, you may have it assign its combat damage to a creature defending
//! player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningGiant
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::ToOneDefendingCreature,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
