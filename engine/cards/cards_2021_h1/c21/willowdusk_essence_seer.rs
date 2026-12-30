// Generated from the card store by `just card header`: notes go below the end marker.
//! Willowdusk, Essence Seer {1}{B}{G}
//! Legendary Creature — Dryad Druid, 3/3
//!
//! {1}, {T}: Choose another target creature. Put a number of +1/+1 counters on it equal to the
//! amount of life you gained this turn or the amount of life you lost this turn, whichever is
//! greater. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GAINED: Amount = Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);
const LOST: Amount = Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn);

pub static CARD: CardDef = Printed::WillowduskEssenceSeer
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&Objects::This)),
                ]),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::If {
                    condition: &Condition::Compare(GAINED, Comparison::AtLeast, LOST),
                    then: &GAINED,
                    otherwise: &LOST,
                },
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
