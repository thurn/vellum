// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Krasis {1}{G}{G}
//! Creature — Beast Mutant, 3/2
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Whenever this creature evolves, put a +1/+1 counter on each other creature you control with a
//! +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature you control with a +1/+1 counter on it".
const OTHERS_WITH_COUNTERS: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    yours(),
    with_counter(CounterKind::PlusOne),
])));

pub static CARD: CardDef = Printed::RenegadeKrasis
    .abilities(&[
        Ability::evolve(),
        Ability::triggered(&Trigger::EVOLVES).effect(&add_counters(
            OTHERS_WITH_COUNTERS,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KRASIS: &str = Card::RenegadeKrasis;
    const BEARS: &str = Prop::GreenCreature;
    const COURSER: &str = Card::CentaurCourser;
    const WOLF: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Renegade Krasis evolves and grows the others that have a counter")
            .hand(P0, &[COURSER])
            .battlefield(P0, &[KRASIS, Card::Forest, Card::Forest, Card::Forest])
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
            )
            .permanents(
                P1,
                &[Permanent::new(WOLF).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(COURSER),
                Resolve,
                stack(1),
                Resolve,
                ME.counters(KRASIS, CounterKind::PlusOne, 1),
                stack(1),
                Resolve,
                ME.counters(KRASIS, CounterKind::PlusOne, 1),
                ME.counters(BEARS, CounterKind::PlusOne, 2),
                ME.counters(COURSER, CounterKind::PlusOne, 0),
                THEM.counters(WOLF, CounterKind::PlusOne, 1),
            ]),
        // A creature evolves only as its evolve ability puts the counter on it (see CR 702.100b).
        Scenario::new("Renegade Krasis doesn't evolve as a spell puts a counter on it")
            .interaction(&[Card::Battlegrowth])
            .hand(P0, &[Card::Battlegrowth])
            .battlefield(P0, &[KRASIS, Card::Forest])
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(Card::Battlegrowth),
                ME.targets(KRASIS),
                Resolve,
                ME.counters(KRASIS, CounterKind::PlusOne, 1),
                stack(0),
                ME.counters(BEARS, CounterKind::PlusOne, 1),
            ]),
    ];
}
