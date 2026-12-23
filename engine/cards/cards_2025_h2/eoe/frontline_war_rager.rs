// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline War-Rager {2}{R}
//! Creature — Kavu Soldier, 2/3
//!
//! At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control two or more tapped creatures".
const TWO_TAPPED: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::FrontlineWarRager
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&TWO_TAPPED)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
