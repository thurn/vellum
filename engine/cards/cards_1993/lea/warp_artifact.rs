// Generated from the card store by `just card header`: notes go below the end marker.
//! Warp Artifact {B}{B}
//! Enchantment — Aura
//!
//! Enchant artifact
//! At the beginning of the upkeep of enchanted artifact's controller, this Aura deals 1 damage to
//! that player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarpArtifact
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
