// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Reflection {1}{W}
//! Instant
//!
//! You gain life equal to target creature's power. The next time that creature would deal damage
//! this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DazzlingReflection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(target()),
            },
            Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Permanents(target()),
                prevention: Prevention::NextTime,
                from: None,
                side: PreventSide::By,
                combat_only: false,
                then: None,
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
