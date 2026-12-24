// Generated from the card store by `just card header`: notes go below the end marker.
//! Duty Beyond Death {1}{W}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Creatures you control gain indestructible until end of turn. Put a +1/+1 counter on each
//! creature you control. (Damage and effects that say "destroy" don't destroy those creatures.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DutyBeyondDeath
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
        add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
