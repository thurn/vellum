// Generated from the card store by `just card header`: notes go below the end marker.
//! Reroute {1}{R}
//! Instant
//!
//! Change the target of target activated ability with a single target. (Mana abilities can't be
//! targeted.)
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reroute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::ActivatedAbility, Filter::Any).with_a_single_target())
        .effect(&sequence(&[
            Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
