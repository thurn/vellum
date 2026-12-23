// Generated from the card store by `just card header`: notes go below the end marker.
//! Redirect Lightning {R}
//! Instant — Lesson
//!
//! As an additional cost to cast this spell, pay 5 life or pay {2}.
//! Change the target of target spell or ability with a single target.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedirectLightning
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::Life(5)]),
        Cost::mana(mana("{2}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell_or_ability().with_a_single_target())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeTheTarget,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
