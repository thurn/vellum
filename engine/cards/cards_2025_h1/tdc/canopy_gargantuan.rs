// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Gargantuan {5}{G}{G}
//! Creature — Dragon, 7/7
//!
//! Flying, ward {2}
//! At the beginning of your upkeep, put a number of +1/+1 counters on each other creature you
//! control equal to that creature's toughness.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyGargantuan
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::AddCounters {
                objects: Objects::Other(&permanents(Filter::All(&[creature(), yours()]))),
                kind: CounterKind::PlusOne,
                count: Amount::OfEach(&Amount::Toughness(Objects::Each)),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
