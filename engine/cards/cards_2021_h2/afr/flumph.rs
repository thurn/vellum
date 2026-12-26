// Generated from the card store by `just card header`: notes go below the end marker.
//! Flumph {1}{W}
//! Creature — Jellyfish, 0/4
//!
//! Defender, flying
//! Whenever this creature is dealt damage, you and target opponent each draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flumph
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(you(), 1), draw(target_player(), 1)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
