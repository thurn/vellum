// Generated from the card store by `just card header`: notes go below the end marker.
//! Botanical Brawler {G}{W}
//! Creature — Elemental Warrior, 0/0
//!
//! Trample
//! This creature enters with two +1/+1 counters on it.
//! Whenever one or more +1/+1 counters are put on another permanent you control, if it's the first
//! time +1/+1 counters have been put on that permanent this turn, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BotanicalBrawler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::PlusOne),
                    vellum_card::Subject::Another(Filter::Whose(&Players::You)),
                )
                .batched()
            },
        )
        .only_if(&Condition::FirstCountersOfKindThisTurn(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRAWLER: &str = Card::BotanicalBrawler;
    const GROWTH: &str = Card::Battlegrowth;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Botanical Brawler grows only for a creature's first counter of the turn")
            .interaction(&[GROWTH])
            .permanents(
                P0,
                &[Permanent::new(BRAWLER).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P0, &[Prop::Vanilla, Card::Forest, Card::Forest])
            .hand(P0, &[GROWTH, GROWTH])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.counters(BRAWLER, CounterKind::PlusOne, 3),
                ME.casts(GROWTH),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.counters(BRAWLER, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("A counter put on Botanical Brawler itself does not trigger it")
            .interaction(&[GROWTH])
            .permanents(
                P0,
                &[Permanent::new(BRAWLER).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[GROWTH])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                stack(0),
                ME.counters(BRAWLER, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("A creature that enters with +1/+1 counters triggers Botanical Brawler")
            .interaction(&[Card::EndlessOne])
            .permanents(
                P0,
                &[Permanent::new(BRAWLER).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[Card::EndlessOne])
            .actions(&[
                ME.casts(Card::EndlessOne),
                ME.x(1),
                Resolve,
                Resolve,
                ME.counters(Card::EndlessOne, CounterKind::PlusOne, 1),
                ME.counters(BRAWLER, CounterKind::PlusOne, 3),
            ]),
    ];
}
