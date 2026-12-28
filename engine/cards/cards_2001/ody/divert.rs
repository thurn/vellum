// Generated from the card store by `just card header`: notes go below the end marker.
//! Divert {U}
//! Instant
//!
//! Change the target of target spell with a single target unless that spell's controller pays {2}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Divert
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell().with_a_single_target())
        .effect(&unless_its_controller_pays(
            &Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }),
            mana("{2}"),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
