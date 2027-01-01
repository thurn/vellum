// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut Propulsion {2}{R}
//! Instant
//!
//! Target creature deals damage to itself equal to its power. If that creature has flying, it deals
//! twice that much damage to itself instead.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static TWICE: Effect = Effect::Damage(DamageInstruction::DealDamageFrom {
    from: target(),
    to: &Recipients::Permanents(target()),
    amount: Amount::Times(2, &Amount::Power(target())),
});

static ONCE: Effect = Effect::Damage(DamageInstruction::DealDamageFrom {
    from: target(),
    to: &Recipients::Permanents(target()),
    amount: Amount::Power(target()),
});

pub static CARD: CardDef = Printed::CutPropulsion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Keywords(Keywords::FLYING)),
            &TWICE,
            &ONCE,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
