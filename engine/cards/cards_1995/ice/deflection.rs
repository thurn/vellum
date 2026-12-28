// Generated from the card store by `just card header`: notes go below the end marker.
//! Deflection {3}{U}
//! Instant
//!
//! Change the target of target spell with a single target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deflection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell().with_a_single_target())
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
