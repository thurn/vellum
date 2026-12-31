// Generated from the card store by `just card header`: notes go below the end marker.
//! Bess, Soul Nourisher {1}{G}{W}
//! Legendary Creature — Human Citizen, 1/1
//!
//! Whenever one or more other creatures you control with base power and toughness 1/1 enter, put a
//! +1/+1 counter on Bess.
//! Whenever Bess attacks, each other creature you control with base power and toughness 1/1 gets
//! +X/+X until end of turn, where X is the number of +1/+1 counters on Bess.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASE_1_1: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    base_power_is(1),
    base_toughness_is(1),
]);

const COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);

pub static CARD: CardDef = Printed::BessSoulNourisher
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Enters,
                    vellum_card::Subject::Another(BASE_1_1),
                )
                .batched()
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                Objects::Other(&permanents(BASE_1_1)),
                &[Modification::plus_pt_by(&COUNTERS, &COUNTERS)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BESS: &str = Card::BessSoulNourisher;
    const ELVES: &str = Card::LlanowarElves;
    const RAISE: &str = Card::RaiseTheAlarm;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two 1/1 tokens that enter together put one counter on Bess")
            .battlefield(P0, &[BESS, Card::Plains, Card::Plains])
            .interaction(&[RAISE])
            .hand(P0, &[RAISE])
            .actions(&[
                ME.casts(RAISE),
                Resolve,
                stack(1),
                Resolve,
                ME.counters(BESS, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("a creature that is not a 1/1 puts no counter on Bess")
            .battlefield(P0, &[BESS, Card::Forest, Card::Forest])
            .hand(P0, &[BEARS])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                stack(0),
                ME.counters(BESS, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Bess gives her other 1/1 creatures a bonus for each counter")
            .interaction(&[ELVES])
            .permanents(
                P0,
                &[
                    Permanent::new(BESS).counters(CounterKind::PlusOne, 2),
                    Permanent::new(ELVES),
                    Permanent::new(BEARS),
                ],
            )
            .actions(&[
                ME.attacks_with(BESS),
                ME.done_attacking(),
                Resolve,
                ME.pt(ELVES, 3, 3),
                ME.pt(BEARS, 2, 2),
                ME.pt(BESS, 3, 3),
            ]),
        Scenario::new("Bess's attack boost adds to Vodalian Hexcatcher's Merfolk bonus")
            .interaction(&[
                Card::UndergroundSea,
                Card::ArcticMerfolk,
                Card::BanewhipPunisher,
                Card::VodalianHexcatcher,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::BessSoulNourisher,
                    Card::ArcticMerfolk,
                ],
            )
            .hand(P0, &[Card::BanewhipPunisher, Card::VodalianHexcatcher])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::BanewhipPunisher),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Target, Card::BanewhipPunisher),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::cast(P0, Card::VodalianHexcatcher),
                Action::choose(P0, DecisionKind::Attacker, Card::BessSoulNourisher),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::BessSoulNourisher,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::VodalianHexcatcher,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::ArcticMerfolk,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
    ];
}
