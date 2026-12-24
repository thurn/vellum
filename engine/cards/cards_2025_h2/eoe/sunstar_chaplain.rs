// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunstar Chaplain {1}{W}
//! Creature — Human Cleric, 3/2
//!
//! At the beginning of your end step, if you control two or more tapped creatures, put a +1/+1
//! counter on target creature you control.
//! {2}, Remove a +1/+1 counter from a creature you control: Tap target artifact or creature.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

/// "Two or more tapped creatures you control."
const TWO_TAPPED: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Tapped,
        creature(),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

/// "Remove a +1/+1 counter from a creature you control."
const REMOVE_A_COUNTER: CostPart = CostPart::Chosen(
    CostAction::RemoveCounter(Some(CounterKind::PlusOne)),
    Chosen {
        zone: Zone::Battlefield,
        filter: creature(),
        other: false,
        measure: Measure::Count(1),
    },
);

pub static CARD: CardDef = Printed::SunstarChaplain
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&TWO_TAPPED)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[REMOVE_A_COUNTER]))
            .target(&TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            )))
            .effect(&Effect::Tap(target())),
    ])
    .card();
