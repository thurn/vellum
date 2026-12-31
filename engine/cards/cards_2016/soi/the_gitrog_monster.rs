// Generated from the card store by `just card header`: notes go below the end marker.
//! The Gitrog Monster {3}{B}{G}
//! Legendary Creature — Frog Horror, 6/6
//!
//! Deathtouch
//! At the beginning of your upkeep, sacrifice The Gitrog Monster unless you sacrifice a land.
//! You may play an additional land on each of your turns.
//! Whenever one or more land cards are put into your graveyard from anywhere, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheGitrogMonster
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::LAND))]),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Types(Types::LAND)),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "A taken Gitrog Monster draws nothing for its owner's land dying with it",
            )
            .interaction(&[Card::DryadArbor, Card::RagsRiches, Card::ToxicDeluge])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Forest, Card::Forest])
            .hand(
                P0,
                &[
                    Card::TheGitrogMonster,
                    Card::ToxicDeluge,
                    Card::DryadArbor,
                    Card::Swamp,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Island; 7])
            .graveyard(P1, &[Card::RagsRiches])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::PlayLand {
                    player: P0,
                    card: Card::Swamp,
                },
                Action::cast(P0, Card::TheGitrogMonster),
                Action::pass(P0),
                Action::PlayLand {
                    player: P0,
                    card: Card::DryadArbor,
                },
                Action::Cast {
                    player: P1,
                    card: Card::RagsRiches,
                    face: FaceIx::BACK,
                    costs: Castings::only(0),
                },
                Action::choose(P0, DecisionKind::ChooseObject, Card::TheGitrogMonster),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P0, Card::ToxicDeluge),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 6 }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::RagsRiches),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::ToxicDeluge),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 14,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::TheGitrogMonster),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::DryadArbor),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: None,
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
