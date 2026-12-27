// Generated from the card store by `just card header`: notes go below the end marker.
//! Structural Collapse {5}{R}
//! Sorcery
//!
//! Target player sacrifices an artifact and a land of their choice. Structural Collapse deals 2
//! damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StructuralCollapse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::ARTIFACT), 1),
            sacrifice_chosen(target_player(), Filter::Types(Types::LAND), 1),
            deal_damage_to(target_player(), 2),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
