// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Mob {R}{R}{R}
//! Creature — Goblin, 3/3
//!
//! Sacrifice this creature: It deals 3 damage divided as you choose among one, two, or three
//! targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggMob
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target().range(1, 3))
        .effect(&deal_divided(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
