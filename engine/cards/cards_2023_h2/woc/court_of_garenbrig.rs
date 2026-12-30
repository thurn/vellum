// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Garenbrig {1}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, distribute two +1/+1 counters among up to two target creatures.
//! Then if you're the monarch, double the number of +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UPKEEP: Effect = sequence(&[
    distribute_counters(CounterKind::PlusOne, 2),
    if_then(
        Condition::Holds(Players::You, PlayerDesignation::Monarch),
        &double_counters(permanents(creature_you_control()), CounterKind::PlusOne),
    ),
]);

pub static CARD: CardDef = Printed::CourtOfGarenbrig
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature().range(0, 2))
            .effect(&UPKEEP),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
