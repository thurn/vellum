// Generated from the card store by `just card header`: notes go below the end marker.
//! Incendiary Flow {1}{R}
//! Sorcery
//!
//! Incendiary Flow deals 3 damage to any target. If a creature dealt damage this way would die this
//! turn, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncendiaryFlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
