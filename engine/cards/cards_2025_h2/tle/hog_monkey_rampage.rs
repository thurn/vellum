// Generated from the card store by `just card header`: notes go below the end marker.
//! Hog-Monkey Rampage {1}{R/G}
//! Instant
//!
//! Choose target creature you control and target creature an opponent controls. Put a +1/+1 counter
//! on the creature you control if it has power 4 or greater. Then those creatures fight each other.
//! (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HogMonkeyRampage
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Power(nth_target(0)),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &add_counters(nth_target(0), CounterKind::PlusOne, 1),
            ),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
