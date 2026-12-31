// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid {2}{U}
//! Creature — Homarid, 2/2
//!
//! This creature enters with a tide counter on it.
//! At the beginning of your upkeep, put a tide counter on this creature.
//! As long as there is exactly one tide counter on this creature, it gets -1/-1.
//! As long as there are exactly three tide counters on this creature, it gets +1/+1.
//! Whenever there are four or more tide counters on this creature, remove all tide counters from
//! it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Homarid
        .abilities(&[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::Tide,
                &Amount::Fixed(1),
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Tide, 1)),
            Ability::triggered(&Trigger::state(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Tide),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )))
            .effect(&Effect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::Tide),
                count: Amount::Counters(this(), CounterKind::Tide),
                up_to: false,
            }),
        ])
        .wordings(&[
            Wording::of(0).refers(&[(1, Reference::It)]),
            Wording::of(2).refers(&[(1, Reference::It)]),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
