// Generated from the card store by `just card header`: notes go below the end marker.
//! Slurrk, All-Ingesting {5}{G}
//! Legendary Creature — Ooze, 0/0
//!
//! Slurrk enters with five +1/+1 counters on it.
//! Whenever Slurrk or another creature you control dies, if it had a +1/+1 counter on it, put a
//! +1/+1 counter on each creature you control that has a +1/+1 counter on it.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SlurrkAllIngesting
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::triggered(&DIES)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                with_counter(CounterKind::PlusOne),
            ))
            .effect(&add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ])),
                CounterKind::PlusOne,
                1,
            )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLURRK: &str = Card::SlurrkAllIngesting;
    const BEAR: &str = Card::GrizzlyBears;
    const MYR: &str = Card::DarksteelMyr;
    const WRATH: &str = Card::DayOfJudgment;
    const SHOCK: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("another countered creature dying gives Slurrk a counter")
            .interaction(&[SHOCK])
            .hand(P0, &[SHOCK])
            .permanents(
                P0,
                &[
                    Permanent::new(SLURRK).counters(CounterKind::PlusOne, 5),
                    Permanent::new(BEAR).counters(CounterKind::PlusOne, 1),
                ],
            )
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(BEAR),
                Resolve,
                ME.has(Zone::Graveyard, BEAR, 1),
                Resolve,
                ME.counters(SLURRK, CounterKind::PlusOne, 6),
            ]),
        Scenario::new("Slurrk dying beside another creature counts the counters it had")
            .hand(P0, &[WRATH])
            .permanents(
                P0,
                &[
                    Permanent::new(SLURRK).counters(CounterKind::PlusOne, 5),
                    Permanent::new(BEAR),
                    Permanent::new(MYR).counters(CounterKind::PlusOne, 1),
                ],
            )
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .interaction(&[WRATH, MYR])
            .actions(&[
                ME.casts(WRATH),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, SLURRK, 1),
                ME.has(Zone::Graveyard, BEAR, 1),
                ME.counters(MYR, CounterKind::PlusOne, 2),
            ]),
    ];
}
