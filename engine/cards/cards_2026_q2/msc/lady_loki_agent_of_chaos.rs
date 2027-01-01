// Generated from the card store by `just card header`: notes go below the end marker.
//! Lady Loki, Agent of Chaos {5}{R}
//! Legendary Creature — God Sorcerer Villain, 5/5
//!
//! Whenever you cast your first instant, sorcery, or Villain spell each turn, exile it, then exile
//! cards from the top of your library until you exile a nonland card. Lady Loki deals damage to
//! each opponent equal to the difference between that spell's mana value and that nonland card's
//! mana value. You may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LadyLokiAgentOfChaos
    .abilities(&[Ability::triggered(
        &Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
                Filter::Subtype(Subtype::Villain),
            ]),
        )
        .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&sequence(&[
        exile(Objects::TriggeredOn),
        Effect::ExileUntil {
            player: you(),
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &for_each_object(
                Objects::Those,
                &sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::AbsoluteDifference(
                            &Amount::ManaValue(Objects::TriggeredOn),
                            &Amount::ManaValue(Objects::Each),
                        ),
                    },
                    may_cast_free(you(), Objects::Each),
                ]),
            ),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lady Loki lets you decline the higher mana value card it finds")
            .interaction(&[Card::Divination])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::LadyLokiAgentOfChaos,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::Divination])
            .library(P0, &[Card::Memnite])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Divination),
                Action::answer(P0, DecisionKind::CastOffer, Pick::Pass),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::Divination),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::Memnite),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::Memnite,
                    count: 0,
                }),
            ]),
        Scenario::new("Lady Loki counts the X of a Blaze in its mana value")
            .interaction(&[Card::Blaze])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::LadyLokiAgentOfChaos,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Blaze])
            .library(P0, &[Card::Memnite])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Blaze),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::CastOffer, Pick::Pass),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::Blaze),
                    count: 1,
                }),
            ]),
        Scenario::new("Lady Loki triggers on a Villain cast after another creature spell")
            .interaction(&[Card::ArmedAssailant])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::LadyLokiAgentOfChaos,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::GrizzlyBears, Card::ArmedAssailant])
            .library(P0, &[Card::Memnite])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::GrizzlyBears),
                Action::cast(P0, Card::ArmedAssailant),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: Card::Memnite,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GrizzlyBears,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ArmedAssailant,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::ArmedAssailant),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::Memnite,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];
}
