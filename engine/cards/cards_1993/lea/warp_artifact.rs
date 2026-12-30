// Generated from the card store by `just card header`: notes go below the end marker.
//! Warp Artifact {B}{B}
//! Enchantment — Aura
//!
//! Enchant artifact
//! At the beginning of the upkeep of enchanted artifact's controller, this Aura deals 1 damage to
//! that player.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarpArtifact
    .abilities(&[Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
