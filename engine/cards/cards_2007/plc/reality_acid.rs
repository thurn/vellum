// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Acid {2}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! Vanishing 3 (This Aura enters with three time counters on it. At the beginning of your upkeep,
//! remove a time counter from it. When the last is removed, sacrifice it.)
//! When this Aura leaves the battlefield, enchanted permanent's controller sacrifices it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityAcid
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice(Objects::Matching(
            &Objects::AttachedTo,
            Filter::Any,
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
