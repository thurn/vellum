// Generated from the card store by `just card header`: notes go below the end marker.
//! Parasitic Bond {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, this Aura deals 2 damage to
//! that player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParasiticBond
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
