// Generated from the card store by `just card header`: notes go below the end marker.
//! Wan Shi Tong, Librarian {X}{U}{U}
//! Legendary Creature — Bird Spirit, 1/1
//!
//! Flash
//! Flying, vigilance
//! When Wan Shi Tong enters, put X +1/+1 counters on him. Then draw half X cards, rounded down.
//! Whenever an opponent searches their library, put a +1/+1 counter on Wan Shi Tong and draw a
//! card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanShiTongLibrarian
    .keywords(
        Keywords::FLASH
            .union(Keywords::FLYING)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        when_enters(&sequence(&[
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            Effect::Draw {
                player: Players::You,
                count: Amount::Half {
                    of: &Amount::X,
                    round_up: false,
                },
            },
        ])),
        Ability::triggered(&Trigger::searches_library(Players::EachOpponent)).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIBRARIAN: &str = Card::WanShiTongLibrarian;
    const DELTA: &str = Card::PollutedDelta;
    const TUTOR: &str = Card::DemonicTutor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Casting Wan Shi Tong for X = 3 puts on three counters and draws one card")
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[LIBRARIAN])
            .hand(P1, &[Card::Forest])
            .library(P0, &[Card::Island, Card::Plains, Card::Swamp])
            .actions(&[
                ME.casts(LIBRARIAN),
                ME.x(3),
                Resolve,
                Resolve,
                ME.counters(LIBRARIAN, CounterKind::PlusOne, 3),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Wan Shi Tong enters with X = 0")
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[LIBRARIAN])
            .hand(P1, &[Card::Forest])
            .actions(&[
                ME.casts(LIBRARIAN),
                ME.x(0),
                Resolve,
                stack(1),
                Resolve,
                ME.counters(LIBRARIAN, CounterKind::PlusOne, 0),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Wan Shi Tong triggers after an opponent's Polluted Delta finds a land")
            .interaction(&[DELTA])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[LIBRARIAN])
            .battlefield(P1, &[DELTA])
            .library(P1, &[Card::Island, Card::Plains])
            .actions(&[
                THEM.activates(DELTA, 0),
                Resolve,
                THEM.picks_up_to(Card::Island),
                THEM.controls(Card::Island, 1),
                ME.counters(LIBRARIAN, CounterKind::PlusOne, 0),
                ME.has_cards(Zone::Hand, 0),
                stack(1),
                Resolve,
                ME.counters(LIBRARIAN, CounterKind::PlusOne, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Your Demonic Tutor does not trigger your Wan Shi Tong")
            .interaction(&[TUTOR])
            .battlefield(P0, &[LIBRARIAN, Card::Swamp, Card::Swamp])
            .hand(P0, &[TUTOR])
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[
                ME.casts(TUTOR),
                Resolve,
                ME.picks(Card::Island),
                ME.has_cards(Zone::Hand, 1),
                ME.counters(LIBRARIAN, CounterKind::PlusOne, 0),
                stack(0),
            ]),
        Scenario::new("Discovering Wan Shi Tong casts it with an X of zero")
            .interaction(&[Card::GeologicalAppraiser, Card::UnboundFlourishing])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::UnboundFlourishing,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::GeologicalAppraiser])
            .library(
                P0,
                &[
                    Card::WanShiTongLibrarian,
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
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::GeologicalAppraiser),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: Card::WanShiTongLibrarian,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GeologicalAppraiser,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::WanShiTongLibrarian,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::WanShiTongLibrarian,
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
            ]),
    ];
}
