// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Flectomancer {U}{R}{R}
//! Creature — Goblin Wizard, 2/2
//!
//! Sacrifice this creature: You may change the targets of target instant or sorcery spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFlectomancer
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&may(
            you(),
            &Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeEveryTarget,
            }),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
