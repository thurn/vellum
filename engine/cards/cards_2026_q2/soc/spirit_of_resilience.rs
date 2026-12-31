// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of Resilience {2}{R}
//! Creature — Spirit Warrior, 2/2
//!
//! Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature, then you
//! may have this creature become a copy of an artifact or creature card from among those cards
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfResilience
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        may_copy_card_that_left(
            this(),
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Spirit of Resilience gets one counter when Morbid Plunder returns two cards",
        )
        .interaction(&[Card::MorbidPlunder])
        .seed(0)
        .at(1, P0, TurnStep::Untap)
        .battlefield(
            P0,
            &[
                Card::SpiritOfResilience,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .hand(P0, &[Card::MorbidPlunder])
        .graveyard(P0, &[Card::GrizzlyBears, Card::Ornithopter])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, Card::MorbidPlunder),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
            Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
            Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(Card::GrizzlyBears),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(Card::Ornithopter),
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::SpiritOfResilience,
                kind: CounterKind::PlusOne,
                count: 1,
            }),
        ]),
        Scenario::new("Spirit of Resilience ignores Bojuka Bog exiling an opponent's graveyard")
            .interaction(&[Card::BojukaBog])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::SpiritOfResilience])
            .hand(P0, &[Card::BojukaBog])
            .library(P0, &[Card::Island; 20])
            .graveyard(P1, &[Card::GrizzlyBears, Card::GrizzlyBears])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::PlayLand {
                    player: P0,
                    card: Card::BojukaBog,
                },
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::SpiritOfResilience,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];
}
