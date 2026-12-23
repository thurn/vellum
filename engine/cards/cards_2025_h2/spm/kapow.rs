// Generated from the card store by `just card header`: notes go below the end marker.
//! Kapow! {2}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. It fights target creature an opponent
//! controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kapow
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
            add_counters(target(), CounterKind::PlusOne, 1),
            fight(target(), nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
