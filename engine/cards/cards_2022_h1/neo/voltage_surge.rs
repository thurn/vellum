// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltage Surge {R}
//! Instant
//!
//! As an additional cost to cast this spell, you may sacrifice an artifact.
//! Voltage Surge deals 2 damage to target creature or planeswalker. If this spell's additional cost
//! was paid, Voltage Surge deals 4 damage instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltageSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&if_else(
            Condition::Paid(CastingKind::Additional),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
