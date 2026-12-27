// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Overseer {8}
//! Artifact Creature — Golem, 0/0
//!
//! At the beginning of your upkeep, put a +1/+1 counter on each creature you control with modular.
//! Modular 6 (This creature enters with six +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundOverseer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
                with_modular(),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::modular(6),
        Ability::modular_dies(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OVERSEER: &str = Card::ArcboundOverseer;
    const WORKER: &str = Card::ArcboundWorker;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "only its controller's creatures with modular get a counter, itself among them",
    )
    .interaction(&[WORKER])
    .at(1, P1, TurnStep::End)
    .permanents(
        P0,
        &[
            Permanent::new(OVERSEER).counters(CounterKind::PlusOne, 6),
            Permanent::new(WORKER).counters(CounterKind::PlusOne, 1),
            Permanent::new(Prop::Vanilla),
        ],
    )
    .permanents(
        P1,
        &[Permanent::new(WORKER).counters(CounterKind::PlusOne, 1)],
    )
    .actions(&[
        advance_to(2, TurnStep::Upkeep),
        Resolve,
        ME.counters(OVERSEER, CounterKind::PlusOne, 7),
        ME.counters(WORKER, CounterKind::PlusOne, 2),
        ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
        THEM.counters(WORKER, CounterKind::PlusOne, 1),
    ])];
}
