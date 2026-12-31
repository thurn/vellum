// Generated from the card store by `just card header`: notes go below the end marker.
//! Indominus Rex, Alpha {1}{U/B}{U/B}{G}{G}
//! Legendary Creature — Dinosaur Mutant, 6/6
//!
//! As Indominus Rex enters, discard any number of creature cards. It enters with a flying counter
//! on it if a card discarded this way has flying. The same is true for first strike, double strike,
//! deathtouch, hexproof, haste, indestructible, lifelink, menace, reach, trample, and vigilance.
//! When Indominus Rex enters, draw a card for each counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KEYWORD_COUNTERS: &[CounterKind] = &[
    CounterKind::Flying,
    CounterKind::FirstStrike,
    CounterKind::DoubleStrike,
    CounterKind::Deathtouch,
    CounterKind::Hexproof,
    CounterKind::Haste,
    CounterKind::Indestructible,
    CounterKind::Lifelink,
    CounterKind::Menace,
    CounterKind::Reach,
    CounterKind::Trample,
    CounterKind::Vigilance,
];

pub static CARD: CardDef = Printed::IndominusRexAlpha
    .abilities(&[
        Ability::replacing(&Replacement::discard_as_enters_for_keyword_counters(
            &creature(),
            KEYWORD_COUNTERS,
        )),
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::Draw {
            player: you(),
            count: Amount::AllCounters(&Objects::This),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Indominus Rex takes a counter of each keyword among ten discarded creatures",
        )
        .interaction(&[
            Card::RograkhSonOfRohgahh,
            Card::AdornedPouncer,
            Card::AnkleBiter,
            Card::GladecoverScout,
            Card::Banehound,
            Card::BontuTheGlorified,
            Card::AerialResponder,
            Card::StonecoilSerpent,
            Card::CodespellCleric,
        ])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Forest,
                Card::Forest,
                Card::Forest,
            ],
        )
        .hand(
            P0,
            &[
                Card::IndominusRexAlpha,
                Card::Ornithopter,
                Card::RograkhSonOfRohgahh,
                Card::AdornedPouncer,
                Card::AnkleBiter,
                Card::GladecoverScout,
                Card::Banehound,
                Card::BontuTheGlorified,
                Card::AerialResponder,
                Card::StonecoilSerpent,
                Card::CodespellCleric,
            ],
        )
        .library(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::IndominusRexAlpha),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::Ornithopter),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::RograkhSonOfRohgahh),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::AdornedPouncer),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::AnkleBiter),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::GladecoverScout),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::Banehound),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::BontuTheGlorified),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::AerialResponder),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::StonecoilSerpent),
            Action::choose(P0, DecisionKind::ChooseUpTo, Card::CodespellCleric),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Flying,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::FirstStrike,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::DoubleStrike,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Deathtouch,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Hexproof,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Haste,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Indestructible,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Lifelink,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Menace,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Reach,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Trample,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::IndominusRexAlpha,
                kind: CounterKind::Vigilance,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 12,
            }),
        ]),
        Scenario::new("Indominus Rex discarding Nullhide Ferox gains hexproof from it")
            .interaction(&[Card::NullhideFerox])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::IndominusRexAlpha, Card::NullhideFerox])
            .library(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::IndominusRexAlpha),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::NullhideFerox),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::IndominusRexAlpha,
                    kind: CounterKind::Hexproof,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::NullhideFerox,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Nullhide Ferox"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];
}
