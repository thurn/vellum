// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of Will {1}{G}
//! Instant
//!
//! Until end of turn, target creature you control gains indestructible and "Whenever this creature
//! is dealt damage, put that many +1/+1 counters on it."
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfWill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .grants(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
