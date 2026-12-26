// Generated from the card store by `just card header`: notes go below the end marker.
//! Frilled Deathspitter {2}{R}
//! Creature — Dinosaur, 3/2
//!
//! Enrage — Whenever this creature is dealt damage, it deals 2 damage to target opponent or
//! planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrilledDeathspitter
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
