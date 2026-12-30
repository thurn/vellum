// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethersnatch {4}{U}{U}
//! Instant
//!
//! Gain control of target spell. You may choose new targets for it. (If that spell becomes a
//! permanent, it enters under your control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aethersnatch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            Effect::OnStack(StackEffect::GainControl { of: target() }),
            Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChooseNew,
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
